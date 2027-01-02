use app::models::{
    Project, ProjectColumn, ProjectContextAttachment, ProjectContextCard, ProjectContextLink, ProjectInvitation,
    ProjectMember, ProjectRole, ProjectTask, ProjectTaskAttachment, ProjectTaskComment, User,
};
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn project_creator_gets_defaults_and_member_access_is_project_scoped(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;

    app.post("/admin/projects")
        .acting_as(&owner)
        .from("/admin/projects/create")
        .form([("name", "Design Factory")])
        .await
        .assert_redirect();
    let project = Project::first_where(Project::name.eq("Design Factory"))
        .await?
        .expect("project should be created");
    let columns = ProjectColumn::query()
        .filter(ProjectColumn::project_id.eq(project.id))
        .order_by(ProjectColumn::position)
        .get()
        .await?;
    assert_eq!(
        columns.iter().map(|column| column.name.as_str()).collect::<Vec<_>>(),
        ["Project", "To Do", "In Process", "Done"]
    );

    app.post(format!("/admin/projects/{}/context", project.id))
        .acting_as(&owner)
        .from(&format!("/admin/projects/{}", project.id))
        .form([("title", "Project overview"), ("body", "Read this first.")])
        .await
        .assert_redirect_to(format!("/admin/projects/{}", project.id));
    let context = ProjectContextCard::first_where(ProjectContextCard::project_id.eq(project.id))
        .await?
        .expect("guidance should be saved separately");

    app.post(format!("/admin/projects/{}/invitations", project.id))
        .acting_as(&owner)
        .from(&format!("/admin/projects/{}/settings", project.id))
        .form([("email", member.email.as_str()), ("role", "member")])
        .await
        .assert_redirect();
    let invite = ProjectInvitation::first_where(ProjectInvitation::email.eq(&member.email))
        .await?
        .expect("invitation should be created");
    app.get(format!("/project-invitations/{}", invite.token))
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Projects/AcceptInvitation");
    app.post(format!("/project-invitations/{}", invite.token))
        .acting_as(&member)
        .await
        .assert_redirect_to(format!("/admin/projects/{}", project.id));
    assert!(
        ProjectMember::query()
            .filter(ProjectMember::project_id.eq(project.id) & ProjectMember::user_id.eq(member.id))
            .exists()
            .await?
    );

    app.post(format!("/admin/projects/{}/context", project.id))
        .acting_as(&member)
        .from(&format!("/admin/projects/{}", project.id))
        .form([("title", "Not allowed"), ("body", "Members can read guidance only.")])
        .await
        .assert_forbidden();

    app.post(format!("/admin/projects/{}/tasks", project.id))
        .acting_as(&member)
        .from(&format!("/admin/projects/{}", project.id))
        .form([
            ("title", "Review home page"),
            ("description", "Review the shared home page."),
            ("priority", "top"),
            ("assigned_to", owner.id.to_string().as_str()),
        ])
        .await
        .assert_redirect();
    let task = ProjectTask::first_where(ProjectTask::title.eq("Review home page"))
        .await?
        .expect("task should be created");
    assert_eq!(task.assigned_to, Some(owner.id));

    app.post(format!("/admin/projects/{}/tasks/{}/comments", project.id, task.id))
        .acting_as(&member)
        .from(&format!("/admin/projects/{}/tasks/{}", project.id, task.id))
        .form([("body", "I am starting this task.")])
        .await
        .assert_redirect_to(format!("/admin/projects/{}/tasks/{}", project.id, task.id));
    let comment = ProjectTaskComment::first_where(ProjectTaskComment::task_id.eq(task.id))
        .await?
        .expect("comment should be saved");
    assert_eq!(comment.author_id, member.id);

    app.get(format!("/admin/projects/{}", project.id))
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Projects/Board")
        .has_count("columns", 4)
        .has_count("context_cards", 1)
        .equals("context_cards.0.id", context.id)
        .has_count("tasks", 1);
    app.get(format!("/admin/projects/{}", project.id))
        .acting_as(&User::factory().create().await?)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn project_administrators_keep_default_columns_fixed_and_archive_custom_columns_safely(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/admin/projects")
        .acting_as(&owner)
        .from("/admin/projects/create")
        .form([("name", "Custom columns")])
        .await
        .assert_redirect();
    let project = Project::first_where(Project::name.eq("Custom columns"))
        .await?
        .expect("project should be created");
    let builtin = ProjectColumn::query()
        .filter(ProjectColumn::project_id.eq(project.id) & ProjectColumn::name.eq("Project"))
        .first_or_fail()
        .await?;
    app.put(format!("/admin/projects/{}/columns/{}", project.id, builtin.id))
        .acting_as(&owner)
        .from(&format!("/admin/projects/{}", project.id))
        .form([("name", "Guidance")])
        .await
        .assert_redirect_back_with_errors(&["name"]);
    app.post(format!("/admin/projects/{}/columns", project.id))
        .acting_as(&owner)
        .from(&format!("/admin/projects/{}", project.id))
        .form([("name", "Review")])
        .await
        .assert_redirect();
    let custom = ProjectColumn::query()
        .filter(ProjectColumn::project_id.eq(project.id) & ProjectColumn::name.eq("Review"))
        .first_or_fail()
        .await?;
    app.post(format!("/admin/projects/{}/columns", project.id))
        .acting_as(&owner)
        .from(&format!("/admin/projects/{}", project.id))
        .form([("name", "review")])
        .await
        .assert_redirect_back_with_errors(&["name"]);
    app.post(format!("/admin/projects/{}/columns", project.id))
        .acting_as(&owner)
        .from(&format!("/admin/projects/{}", project.id))
        .form([("name", "to do")])
        .await
        .assert_redirect_back_with_errors(&["name"]);
    app.delete(format!("/admin/projects/{}/columns/{}", project.id, custom.id))
        .acting_as(&owner)
        .from(&format!("/admin/projects/{}", project.id))
        .await
        .assert_redirect();
    assert!(ProjectColumn::find_or_fail(custom.id).await?.is_archived);
    Ok(())
}

#[laravel::test]
async fn project_administrators_can_soft_archive_guidance_but_members_cannot(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let project = create!(Project {
        name: "Guidance archive",
        created_by: owner.id,
    })
    .await?;
    create!(ProjectMember {
        project_id: project.id,
        user_id: owner.id,
        role: ProjectRole::Administrator.as_str(),
    })
    .await?;
    create!(ProjectMember {
        project_id: project.id,
        user_id: member.id,
        role: ProjectRole::Member.as_str(),
    })
    .await?;
    let card = create!(ProjectContextCard {
        project_id: project.id,
        title: "Project overview",
        body: "Read these instructions before starting.",
        created_by: owner.id,
        edited_by: owner.id,
        archived_at: None,
    })
    .await?;

    app.delete(format!("/admin/projects/{}/context/{}", project.id, card.id))
        .acting_as(&member)
        .from(&format!("/admin/projects/{}", project.id))
        .await
        .assert_forbidden();
    assert!(ProjectContextCard::find_or_fail(card.id).await?.archived_at.is_none());

    app.delete(format!("/admin/projects/{}/context/{}", project.id, card.id))
        .acting_as(&owner)
        .from(&format!("/admin/projects/{}", project.id))
        .await
        .assert_redirect_to(format!("/admin/projects/{}", project.id));

    let archived = ProjectContextCard::find_or_fail(card.id).await?;
    assert!(archived.archived_at.is_some());
    app.get(format!("/admin/projects/{}", project.id))
        .acting_as(&member)
        .await
        .assert_inertia()
        .component("Projects/Board")
        .has_count("context_cards", 0);

    Ok(())
}

#[laravel::test]
async fn invitation_expiry_resend_revoke_and_email_authorization_are_enforced(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let invitee = User::factory().create().await?;
    let other = User::factory().create().await?;
    let project = create!(Project {
        name: "Invitation lifecycle",
        created_by: owner.id,
    })
    .await?;
    let owner_membership = create!(ProjectMember {
        project_id: project.id,
        user_id: owner.id,
        role: ProjectRole::Administrator.as_str(),
    })
    .await?;
    app.post(format!("/admin/projects/{}/invitations", project.id))
        .acting_as(&owner)
        .from(&format!("/admin/projects/{}/settings", project.id))
        .form([("email", invitee.email.as_str()), ("role", "member")])
        .await
        .assert_redirect();
    let mut invitation = ProjectInvitation::first_where(ProjectInvitation::email.eq(&invitee.email))
        .await?
        .expect("invitation should be created");
    let old_token = invitation.token.clone();

    app.post(format!("/project-invitations/{old_token}"))
        .acting_as(&other)
        .await
        .assert_forbidden();
    update!(invitation {
        expires_at: laravel::now().minus(1.days()).timestamp()
    })
    .await?;
    app.get(format!("/project-invitations/{old_token}"))
        .acting_as(&invitee)
        .await
        .assert_not_found();
    app.get(format!("/admin/projects/{}/settings", project.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Projects/Settings")
        .equals("invitations.0.status", "expired");

    app.post(format!(
        "/admin/projects/{}/invitations/{}/resend",
        project.id, invitation.id
    ))
    .acting_as(&owner)
    .from(&format!("/admin/projects/{}/settings", project.id))
    .await
    .assert_redirect();
    invitation = ProjectInvitation::find_or_fail(invitation.id).await?;
    assert_ne!(invitation.token, old_token);
    assert!(invitation.expires_at > laravel::now().timestamp());
    app.get(format!("/project-invitations/{}", invitation.token))
        .acting_as(&invitee)
        .await
        .assert_ok();
    app.get(format!("/admin/projects/{}/settings", project.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("invitations.0.status", "pending");

    app.delete(format!("/admin/projects/{}/invitations/{}", project.id, invitation.id))
        .acting_as(&owner)
        .from(&format!("/admin/projects/{}/settings", project.id))
        .await
        .assert_redirect();
    app.get(format!("/project-invitations/{}", invitation.token))
        .acting_as(&invitee)
        .await
        .assert_not_found();
    assert!(ProjectMember::find(owner_membership.id).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn context_guidance_links_and_files_are_scoped_and_admin_managed(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let project = create!(Project {
        name: "Context attachments",
        created_by: owner.id,
    })
    .await?;
    create!(ProjectMember {
        project_id: project.id,
        user_id: owner.id,
        role: ProjectRole::Administrator.as_str(),
    })
    .await?;
    create!(ProjectMember {
        project_id: project.id,
        user_id: member.id,
        role: ProjectRole::Member.as_str(),
    })
    .await?;

    app.post(format!("/admin/projects/{}/context", project.id))
        .acting_as(&owner)
        .from(&format!("/admin/projects/{}", project.id))
        .form([
            ("title", "Project guide"),
            ("body", "Read these references before starting."),
            ("links", "https://example.test/guide\nhttps://example.test/design"),
        ])
        .await
        .assert_redirect();
    let mut card = ProjectContextCard::first_where(ProjectContextCard::project_id.eq(project.id))
        .await?
        .expect("guidance should be saved");
    let original_created_at = card.created_at;
    let original_updated_at = card.updated_at;
    let links = ProjectContextLink::query()
        .filter(ProjectContextLink::context_card_id.eq(card.id))
        .order_by(ProjectContextLink::position)
        .get()
        .await?;
    assert_eq!(links.len(), 2);
    assert_eq!(links[0].url, "https://example.test/guide");

    app.travel(2.seconds());
    app.put(format!("/admin/projects/{}/context/{}", project.id, card.id))
        .acting_as(&owner)
        .from(&format!("/admin/projects/{}", project.id))
        .form([
            ("title", "Updated guide"),
            ("body", "Updated project instructions."),
            ("links", "https://example.test/updated"),
        ])
        .await
        .assert_redirect();
    card = ProjectContextCard::find_or_fail(card.id).await?;
    assert_eq!(card.title, "Updated guide");
    assert!(card.updated_at > original_updated_at);
    let links = ProjectContextLink::query()
        .filter(ProjectContextLink::context_card_id.eq(card.id))
        .get()
        .await?;
    assert_eq!(
        links.iter().map(|link| link.url.as_str()).collect::<Vec<_>>(),
        ["https://example.test/updated"]
    );

    app.put(format!("/admin/projects/{}/context/{}", project.id, card.id))
        .acting_as(&owner)
        .from(&format!("/admin/projects/{}", project.id))
        .form([
            ("title", "Must not save"),
            ("body", "The previous link should be preserved."),
            ("links", "javascript:alert(1)"),
        ])
        .await
        .assert_redirect_back_with_errors(&["links"]);
    assert_eq!(ProjectContextCard::find_or_fail(card.id).await?.title, "Updated guide");

    app.post(format!(
        "/admin/projects/{}/context/{}/attachments",
        project.id, card.id
    ))
    .acting_as(&member)
    .attach("file", Attachment::fake_image("guide.png", 16, 12))
    .await
    .assert_forbidden();
    app.post(format!(
        "/admin/projects/{}/context/{}/attachments",
        project.id, card.id
    ))
    .acting_as(&owner)
    .attach("file", Attachment::fake_image("guide.png", 16, 12))
    .from(&format!("/admin/projects/{}", project.id))
    .await
    .assert_redirect();
    let file = ProjectContextAttachment::first_where(ProjectContextAttachment::context_card_id.eq(card.id))
        .await?
        .expect("context attachment should be saved");
    assert!(file.thumbnail_path.is_some());

    app.get(format!("/admin/projects/{}", project.id))
        .acting_as(&member)
        .await
        .assert_inertia()
        .component("Projects/Board")
        .equals("context_cards.0.created_at", original_created_at.to_string())
        .equals("context_cards.0.updated_at", card.updated_at.to_string())
        .equals("context_cards.0.links.0", "https://example.test/updated")
        .equals("context_cards.0.attachments.0.original_name", "guide.png");
    app.get(format!(
        "/admin/projects/{}/context/{}/attachments/{}",
        project.id, card.id, file.id
    ))
    .acting_as(&member)
    .await
    .assert_ok();
    app.get(format!(
        "/admin/projects/{}/context/{}/attachments/{}/preview",
        project.id, card.id, file.id
    ))
    .acting_as(&member)
    .await
    .assert_ok();
    app.get(format!(
        "/admin/projects/{}/context/{}/attachments/{}",
        project.id, card.id, file.id
    ))
    .acting_as(&outsider)
    .await
    .assert_not_found();
    app.delete(format!(
        "/admin/projects/{}/context/{}/attachments/{}",
        project.id, card.id, file.id
    ))
    .acting_as(&member)
    .from(&format!("/admin/projects/{}", project.id))
    .await
    .assert_forbidden();
    app.delete(format!(
        "/admin/projects/{}/context/{}/attachments/{}",
        project.id, card.id, file.id
    ))
    .acting_as(&owner)
    .from(&format!("/admin/projects/{}", project.id))
    .await
    .assert_redirect();
    assert!(ProjectContextAttachment::find(file.id).await?.is_none());
    Ok(())
}

#[laravel::test]
async fn project_membership_changes_reassign_tasks_and_preserve_an_administrator(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let project = create!(Project {
        name: "Member lifecycle",
        created_by: owner.id,
    })
    .await?;
    let owner_membership = create!(ProjectMember {
        project_id: project.id,
        user_id: owner.id,
        role: ProjectRole::Administrator.as_str(),
    })
    .await?;
    let member_membership = create!(ProjectMember {
        project_id: project.id,
        user_id: member.id,
        role: ProjectRole::Member.as_str(),
    })
    .await?;
    let todo = create!(ProjectColumn {
        project_id: project.id,
        name: "To Do",
        position: 1,
        is_builtin: true,
        is_archived: false,
    })
    .await?;
    let task = create!(ProjectTask {
        project_id: project.id,
        column_id: todo.id,
        title: "Assigned work",
        description: "Reassign when membership ends.",
        created_by: owner.id,
        assigned_to: Some(member.id),
        edited_by: owner.id,
        priority: "medium",
    })
    .await?;

    app.post(format!(
        "/admin/projects/{}/members/{}/role",
        project.id, member_membership.id
    ))
    .acting_as(&outsider)
    .from(&format!("/admin/projects/{}/settings", project.id))
    .form([("role", "administrator")])
    .await
    .assert_not_found();
    app.post(format!(
        "/admin/projects/{}/members/{}/role",
        project.id, owner_membership.id
    ))
    .acting_as(&owner)
    .from(&format!("/admin/projects/{}/settings", project.id))
    .form([("role", "member")])
    .await
    .assert_redirect_back_with_errors(&["role"]);
    app.post(format!(
        "/admin/projects/{}/members/{}/role",
        project.id, member_membership.id
    ))
    .acting_as(&owner)
    .from(&format!("/admin/projects/{}/settings", project.id))
    .form([("role", "administrator")])
    .await
    .assert_redirect();
    assert_eq!(
        ProjectMember::find_or_fail(member_membership.id).await?.role,
        "administrator"
    );
    app.post(format!(
        "/admin/projects/{}/members/{}/role",
        project.id, member_membership.id
    ))
    .acting_as(&owner)
    .from(&format!("/admin/projects/{}/settings", project.id))
    .form([("role", "member")])
    .await
    .assert_redirect();
    assert_eq!(ProjectMember::find_or_fail(member_membership.id).await?.role, "member");

    app.delete(format!(
        "/admin/projects/{}/members/{}",
        project.id, owner_membership.id
    ))
    .acting_as(&member)
    .from(&format!("/admin/projects/{}/settings", project.id))
    .form([("reassign_to", member.id.to_string().as_str())])
    .await
    .assert_forbidden();
    app.delete(format!(
        "/admin/projects/{}/members/{}",
        project.id, member_membership.id
    ))
    .acting_as(&owner)
    .from(&format!("/admin/projects/{}/settings", project.id))
    .form([("reassign_to", owner.id.to_string().as_str())])
    .await
    .assert_redirect();
    let task = ProjectTask::find_or_fail(task.id).await?;
    assert_eq!(task.assigned_to, Some(owner.id));
    assert_eq!(task.edited_by, owner.id);
    assert!(ProjectMember::find(member_membership.id).await?.is_none());

    app.delete(format!(
        "/admin/projects/{}/members/{}",
        project.id, owner_membership.id
    ))
    .acting_as(&owner)
    .from(&format!("/admin/projects/{}/settings", project.id))
    .form([("reassign_to", "")])
    .await
    .assert_redirect_back_with_errors(&["member"]);
    assert!(ProjectMember::find(owner_membership.id).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn administrators_can_demote_themselves_and_land_on_the_member_board(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let next_administrator = User::factory().create().await?;
    app.post("/admin/projects")
        .acting_as(&owner)
        .from("/admin/projects/create")
        .form([("name", "Self demotion")])
        .await
        .assert_redirect();
    let project = Project::first_where(Project::name.eq("Self demotion"))
        .await?
        .expect("project should be created");
    create!(ProjectMember {
        project_id: project.id,
        user_id: next_administrator.id,
        role: ProjectRole::Administrator.as_str(),
    })
    .await?;
    let owner_membership = ProjectMember::query()
        .filter(ProjectMember::project_id.eq(project.id) & ProjectMember::user_id.eq(owner.id))
        .first_or_fail()
        .await?;

    app.post(format!(
        "/admin/projects/{}/members/{}/role",
        project.id, owner_membership.id
    ))
    .acting_as(&owner)
    .from(&format!("/admin/projects/{}/settings", project.id))
    .form([("role", "member")])
    .follow_redirects()
    .await
    .assert_ok()
    .assert_inertia()
    .component("Projects/Board")
    .equals(
        "status",
        "Your project role is now Member. You still have access to this project.",
    );

    assert_eq!(ProjectMember::find_or_fail(owner_membership.id).await?.role, "member");
    app.get(format!("/admin/projects/{}", project.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Projects/Board")
        .equals("is_admin", false);

    Ok(())
}

#[laravel::test]
async fn task_and_comment_lifecycle_updates_editor_timestamps_and_keeps_failed_changes(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let other_member = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let project = create!(Project {
        name: "Task lifecycle",
        created_by: owner.id,
    })
    .await?;
    for (user, role) in [
        (&owner, ProjectRole::Administrator.as_str()),
        (&member, ProjectRole::Member.as_str()),
        (&other_member, ProjectRole::Member.as_str()),
    ] {
        create!(ProjectMember {
            project_id: project.id,
            user_id: user.id,
            role,
        })
        .await?;
    }
    let todo = create!(ProjectColumn {
        project_id: project.id,
        name: "To Do",
        position: 1,
        is_builtin: true,
        is_archived: false,
    })
    .await?;
    let done = create!(ProjectColumn {
        project_id: project.id,
        name: "Done",
        position: 2,
        is_builtin: true,
        is_archived: false,
    })
    .await?;
    let task = create!(ProjectTask {
        project_id: project.id,
        column_id: todo.id,
        title: "Original task",
        description: "Original description.",
        created_by: owner.id,
        assigned_to: None,
        edited_by: owner.id,
        priority: "medium",
    })
    .await?;
    let original_updated_at = task.updated_at;

    app.travel(2.seconds());
    app.put(format!("/admin/projects/{}/tasks/{}", project.id, task.id))
        .acting_as(&member)
        .from(&format!("/admin/projects/{}/tasks/{}", project.id, task.id))
        .form([
            ("title", "Edited task"),
            ("description", "Edited description."),
            ("priority", "urgent"),
            ("assigned_to", owner.id.to_string().as_str()),
        ])
        .await
        .assert_redirect_to(format!("/admin/projects/{}/tasks/{}", project.id, task.id));
    let task = ProjectTask::find_or_fail(task.id).await?;
    assert_eq!(task.edited_by, member.id);
    assert!(task.updated_at > original_updated_at);
    assert_eq!(task.assigned_to, Some(owner.id));

    app.put(format!("/admin/projects/{}/tasks/{}", project.id, task.id))
        .acting_as(&member)
        .from(&format!("/admin/projects/{}/tasks/{}", project.id, task.id))
        .form([
            ("title", "Rejected draft"),
            ("description", "This assignment is not valid."),
            ("priority", "urgent"),
            ("assigned_to", outsider.id.to_string().as_str()),
        ])
        .await
        .assert_redirect_back_with_errors(&["assigned_to"]);
    assert_eq!(ProjectTask::find_or_fail(task.id).await?.title, "Edited task");

    app.post(format!("/admin/projects/{}/tasks/{}/move", project.id, task.id))
        .acting_as(&member)
        .from(&format!("/admin/projects/{}/tasks/{}", project.id, task.id))
        .form([("column_id", done.id.to_string().as_str())])
        .await
        .assert_redirect_to(format!("/admin/projects/{}/tasks/{}", project.id, task.id));
    let after_move = ProjectTask::find_or_fail(task.id).await?;
    assert_eq!(after_move.column_id, done.id);
    assert_eq!(after_move.edited_by, member.id);
    let project_column = create!(ProjectColumn {
        project_id: project.id,
        name: "Project",
        position: 0,
        is_builtin: true,
        is_archived: false,
    })
    .await?;
    app.post(format!("/admin/projects/{}/tasks/{}/move", project.id, task.id))
        .acting_as(&member)
        .from(&format!("/admin/projects/{}/tasks/{}", project.id, task.id))
        .form([("column_id", project_column.id.to_string().as_str())])
        .await
        .assert_redirect_back_with_errors(&["column_id"]);
    assert_eq!(ProjectTask::find_or_fail(task.id).await?.column_id, done.id);

    app.travel(4.seconds());
    app.post(format!("/admin/projects/{}/tasks/{}/comments", project.id, task.id))
        .acting_as(&member)
        .from(&format!("/admin/projects/{}/tasks/{}", project.id, task.id))
        .form([("body", "Keep this change.")])
        .await
        .assert_redirect();
    let comment = ProjectTaskComment::first_where(ProjectTaskComment::task_id.eq(task.id))
        .await?
        .expect("comment should be saved");
    let after_comment = ProjectTask::find_or_fail(task.id).await?;
    assert_eq!(after_comment.edited_by, member.id);
    assert!(after_comment.updated_at > after_move.updated_at);

    app.travel(6.seconds());
    app.put(format!(
        "/admin/projects/{}/tasks/{}/comments/{}",
        project.id, task.id, comment.id
    ))
    .acting_as(&other_member)
    .from(&format!("/admin/projects/{}/tasks/{}", project.id, task.id))
    .form([("body", "Unauthorized edit")])
    .await
    .assert_forbidden();
    app.put(format!(
        "/admin/projects/{}/tasks/{}/comments/{}",
        project.id, task.id, comment.id
    ))
    .acting_as(&owner)
    .from(&format!("/admin/projects/{}/tasks/{}", project.id, task.id))
    .form([("body", "Admin correction")])
    .await
    .assert_redirect();
    let comment = ProjectTaskComment::find_or_fail(comment.id).await?;
    assert_eq!(comment.body, "Admin correction");
    assert!(comment.updated_at > after_comment.updated_at);
    assert_eq!(ProjectTask::find_or_fail(task.id).await?.edited_by, owner.id);
    app.delete(format!(
        "/admin/projects/{}/tasks/{}/comments/{}",
        project.id, task.id, comment.id
    ))
    .acting_as(&member)
    .from(&format!("/admin/projects/{}/tasks/{}", project.id, task.id))
    .await
    .assert_redirect();
    assert!(ProjectTaskComment::find(comment.id).await?.is_none());
    assert_eq!(ProjectTask::find_or_fail(task.id).await?.edited_by, member.id);

    app.delete(format!("/admin/projects/{}/tasks/{}", project.id, task.id))
        .acting_as(&member)
        .from(&format!("/admin/projects/{}", project.id))
        .await
        .assert_redirect();
    assert!(ProjectTask::find(task.id).await?.is_none());
    Ok(())
}

#[laravel::test]
async fn task_attachment_validation_access_preview_delete_and_draft_preservation_work(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let uploader = User::factory().create().await?;
    let other_member = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let project = create!(Project {
        name: "Task files",
        created_by: owner.id,
    })
    .await?;
    for (user, role) in [
        (&owner, ProjectRole::Administrator.as_str()),
        (&uploader, ProjectRole::Member.as_str()),
        (&other_member, ProjectRole::Member.as_str()),
    ] {
        create!(ProjectMember {
            project_id: project.id,
            user_id: user.id,
            role,
        })
        .await?;
    }
    let todo = create!(ProjectColumn {
        project_id: project.id,
        name: "To Do",
        position: 1,
        is_builtin: true,
        is_archived: false,
    })
    .await?;
    let task = create!(ProjectTask {
        project_id: project.id,
        column_id: todo.id,
        title: "Upload review",
        description: "Keep the selected file until the server accepts it.",
        created_by: owner.id,
        assigned_to: None,
        edited_by: owner.id,
        priority: "medium",
    })
    .await?;
    let task_path = format!("/admin/projects/{}/tasks/{}", project.id, task.id);

    app.post(format!("{task_path}/attachments"))
        .acting_as(&uploader)
        .from(&task_path)
        .attach("file", Attachment::from_data(b"not allowed".to_vec(), "payload.exe"))
        .await
        .assert_redirect_back_with_errors(&["file"]);
    app.post(format!("{task_path}/attachments"))
        .acting_as(&uploader)
        .from(&task_path)
        .attach("file", Attachment::fake("large.txt", 10_241))
        .await
        .assert_redirect_back_with_errors(&["file"]);
    app.post(format!("{task_path}/attachments"))
        .acting_as(&uploader)
        .from(&task_path)
        .attach("file", Attachment::from_data(b"broken".to_vec(), "broken.png"))
        .await
        .assert_redirect_back_with_errors(&["file"]);
    assert_eq!(ProjectTaskAttachment::query().count().await?, 0);

    app.post(format!("{task_path}/attachments"))
        .acting_as(&uploader)
        .from(&task_path)
        .attach("file", Attachment::fake_image("reference.png", 32, 24))
        .await
        .assert_redirect_to(&task_path);
    let file = ProjectTaskAttachment::first_where(ProjectTaskAttachment::task_id.eq(task.id))
        .await?
        .expect("valid file should be attached");
    assert!(file.thumbnail_path.is_some());
    assert_eq!(ProjectTask::find_or_fail(task.id).await?.edited_by, uploader.id);
    app.get(format!("{task_path}/attachments/{}", file.id))
        .acting_as(&uploader)
        .await
        .assert_ok();
    app.get(format!("{task_path}/attachments/{}/preview", file.id))
        .acting_as(&other_member)
        .await
        .assert_ok();
    app.get(format!("{task_path}/attachments/{}", file.id))
        .acting_as(&outsider)
        .await
        .assert_not_found();
    app.delete(format!("{task_path}/attachments/{}", file.id))
        .acting_as(&other_member)
        .from(&task_path)
        .await
        .assert_forbidden();
    app.delete(format!("{task_path}/attachments/{}", file.id))
        .acting_as(&owner)
        .from(&task_path)
        .await
        .assert_redirect();
    assert!(ProjectTaskAttachment::find(file.id).await?.is_none());
    Ok(())
}
