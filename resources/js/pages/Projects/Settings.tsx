import { Head, Link, router, useForm } from '@inertiajs/react';
import { useRef, useState } from 'react';
import type { FormEvent } from 'react';

import { AdminShell } from '../../components/AdminShell';
import { ConfirmActionDialog } from '../../components/ConfirmActionDialog';

interface Project {
    id: number;
    name: string;
}
interface Member {
    id: number;
    user_id: number;
    name: string;
    email: string;
    role: 'administrator' | 'member';
}
interface Invitation {
    id: number;
    email: string;
    role: string;
    status: 'pending' | 'accepted' | 'expired' | 'revoked';
    invite_path: string | null;
    expires_at: string;
}
interface Props {
    user: string;
    project: Project;
    members: Member[];
    invitations: Invitation[];
}
interface InviteData {
    email: string;
    role: 'member' | 'administrator';
}

function roleName(role: Member['role']) {
    return role === 'administrator' ? 'Administrator' : 'Member';
}

export default function ProjectSettings({ invitations, members, project, user }: Props) {
    const inviteForm = useForm<InviteData>({ email: '', role: 'member' });
    const roleChangeTriggerRef = useRef<HTMLElement | null>(null);
    const [copyState, setCopyState] = useState('');
    const [roleChange, setRoleChange] = useState<{ member: Member; role: Member['role'] } | null>(null);
    const [roleChangeBusy, setRoleChangeBusy] = useState(false);
    const [roleErrors, setRoleErrors] = useState<Record<number, string>>({});

    function invite(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        inviteForm.post(`/admin/projects/${project.id}/invitations`, { onSuccess: () => inviteForm.reset() });
    }

    function requestRoleChange(member: Member, role: Member['role'], trigger: HTMLSelectElement) {
        if (role === member.role) return;

        roleChangeTriggerRef.current = trigger;
        setRoleErrors((errors) => {
            const nextErrors = { ...errors };
            delete nextErrors[member.id];
            return nextErrors;
        });
        setRoleChange({ member, role });
    }

    function confirmRoleChange() {
        if (!roleChange) return;

        const { member, role } = roleChange;
        setRoleChangeBusy(true);
        router.post(
            `/admin/projects/${project.id}/members/${member.id}/role`,
            { role },
            {
                onSuccess: () => setRoleChange(null),
                onError: (errors) => {
                    setRoleErrors((current) => ({
                        ...current,
                        [member.id]: errors.role ?? 'The project role could not be changed. Try again.',
                    }));
                    setRoleChange(null);
                },
                onHttpException: () => {
                    setRoleErrors((current) => ({
                        ...current,
                        [member.id]: 'The project role could not be changed. Try again when the service is available.',
                    }));
                    setRoleChange(null);
                },
                onFinish: () => setRoleChangeBusy(false),
            },
        );
    }

    async function copyInvite(path: string) {
        try {
            await navigator.clipboard.writeText(new URL(path, window.location.origin).toString());
            setCopyState('Invitation link copied.');
        } catch {
            setCopyState('Copy unavailable. Select and copy the invitation link manually.');
        }
    }
    function removeMember(member: Member, reassignTo: string) {
        if (
            !window.confirm(
                `Remove ${member.name} from ${project.name}? Any tasks assigned to them will be ${reassignTo ? 'reassigned' : 'left unassigned'}.`,
            )
        )
            return;
        router.delete(`/admin/projects/${project.id}/members/${member.id}`, {
            data: { reassign_to: reassignTo || null },
        });
    }

    return (
        <>
            <Head title={`${project.name} settings`} />
            <AdminShell current="projects" user={user}>
                <main className="py-8 lg:py-10">
                    <div className="page-container max-w-5xl">
                        <Link
                            className="inline-flex min-h-11 items-center text-sm text-muted underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                            href={`/admin/projects/${project.id}`}
                        >
                            ← Back to board
                        </Link>
                        <header className="mt-5">
                            <p className="text-xs font-semibold tracking-[0.18em] text-muted">PROJECT ADMINISTRATION</p>
                            <h1 className="mt-2 break-words font-sans text-4xl tracking-[-0.045em] sm:text-5xl">
                                {project.name} settings
                            </h1>
                            <p className="mt-3 text-sm leading-6 text-muted">
                                Manage project membership and invitation access. Workspace administrator status does not
                                grant access to this project.
                            </p>
                        </header>

                        <section className="mt-6 rounded-2xl border border-line bg-surface p-4 sm:p-6">
                            <h2 className="text-xl font-semibold">Invite a member</h2>
                            <p className="mt-1 text-sm leading-6 text-muted">
                                An invitation link only grants access to the matching signed-in email. Share it directly
                                with that person.
                            </p>
                            <form className="mt-4 flex flex-col gap-3 sm:flex-row" onSubmit={invite}>
                                <label className="min-w-0 flex-1 text-sm font-semibold" htmlFor="invite-email">
                                    Email address
                                    <input
                                        aria-describedby={inviteForm.errors.email ? 'invite-email-error' : undefined}
                                        aria-invalid={Boolean(inviteForm.errors.email)}
                                        autoComplete="email"
                                        className="form-control mt-1 min-h-11"
                                        id="invite-email"
                                        onChange={(event) => inviteForm.setData('email', event.target.value)}
                                        required
                                        type="email"
                                        value={inviteForm.data.email}
                                    />
                                    {inviteForm.errors.email && (
                                        <span
                                            className="mt-1 block text-sm font-normal text-danger"
                                            id="invite-email-error"
                                            role="alert"
                                        >
                                            {inviteForm.errors.email}
                                        </span>
                                    )}
                                </label>
                                <label className="text-sm font-semibold" htmlFor="invite-role">
                                    Project role
                                    <select
                                        className="form-control mt-1 min-h-11"
                                        id="invite-role"
                                        onChange={(event) =>
                                            inviteForm.setData('role', event.target.value as InviteData['role'])
                                        }
                                        value={inviteForm.data.role}
                                    >
                                        <option value="member">Member</option>
                                        <option value="administrator">Administrator</option>
                                    </select>
                                </label>
                                <button
                                    className="min-h-11 self-end rounded-lg bg-ink px-4 text-sm font-semibold text-white disabled:opacity-60"
                                    disabled={inviteForm.processing}
                                    type="submit"
                                >
                                    Create invitation
                                </button>
                            </form>
                            {copyState && (
                                <p className="mt-3 text-sm text-muted" role="status">
                                    {copyState}
                                </p>
                            )}
                        </section>

                        <section className="mt-5 rounded-2xl border border-line bg-surface p-4 sm:p-6">
                            <h2 className="text-xl font-semibold">Project members</h2>
                            <p className="mt-1 text-sm text-muted">Only active members can view this project.</p>
                            <ul className="mt-4 grid gap-3">
                                {members.map((member) => (
                                    <li className="min-w-0 rounded-xl border border-line bg-paper p-4" key={member.id}>
                                        <div className="flex min-w-0 flex-col gap-3 md:flex-row md:items-center md:justify-between">
                                            <div className="min-w-0">
                                                <p className="break-words font-semibold">{member.name}</p>
                                                <p className="break-all text-sm text-muted">{member.email}</p>
                                            </div>
                                            <div className="flex flex-wrap items-center gap-2">
                                                <label
                                                    className="text-xs font-semibold text-muted"
                                                    htmlFor={`role-${member.id}`}
                                                >
                                                    Project role
                                                </label>
                                                <select
                                                    aria-describedby={
                                                        roleErrors[member.id] ? `role-${member.id}-error` : undefined
                                                    }
                                                    aria-invalid={Boolean(roleErrors[member.id])}
                                                    className="form-control min-h-10"
                                                    id={`role-${member.id}`}
                                                    onChange={(event) =>
                                                        requestRoleChange(
                                                            member,
                                                            event.target.value as Member['role'],
                                                            event.currentTarget,
                                                        )
                                                    }
                                                    value={member.role}
                                                >
                                                    <option value="administrator">Administrator</option>
                                                    <option value="member">Member</option>
                                                </select>
                                            </div>
                                        </div>
                                        {roleErrors[member.id] && (
                                            <p
                                                className="mt-2 text-sm text-danger"
                                                id={`role-${member.id}-error`}
                                                role="alert"
                                            >
                                                {roleErrors[member.id]}
                                            </p>
                                        )}
                                        {members.length > 1 && (
                                            <RemoveMemberForm
                                                member={member}
                                                members={members}
                                                onRemove={removeMember}
                                            />
                                        )}
                                    </li>
                                ))}
                            </ul>
                        </section>

                        <section className="mt-5 rounded-2xl border border-line bg-surface p-4 sm:p-6">
                            <h2 className="text-xl font-semibold">Invitations</h2>
                            {invitations.length === 0 ? (
                                <p className="mt-3 rounded-xl border border-dashed border-line bg-paper p-4 text-sm text-muted">
                                    No invitations have been created.
                                </p>
                            ) : (
                                <ul className="mt-4 grid gap-3">
                                    {invitations.map((invite) => (
                                        <li
                                            className="min-w-0 rounded-xl border border-line bg-paper p-4"
                                            key={invite.id}
                                        >
                                            <div className="flex min-w-0 flex-col gap-3 sm:flex-row sm:items-start sm:justify-between">
                                                <div className="min-w-0">
                                                    <p className="break-all font-semibold">{invite.email}</p>
                                                    <p className="mt-1 text-sm text-muted">
                                                        {invite.role === 'member' ? 'Member' : 'Administrator'} ·{' '}
                                                        <span className="capitalize">{invite.status}</span>
                                                    </p>
                                                    {invite.status === 'pending' && (
                                                        <time
                                                            className="mt-1 block text-xs text-muted"
                                                            dateTime={invite.expires_at}
                                                        >
                                                            Expires {new Date(invite.expires_at).toLocaleString()}
                                                        </time>
                                                    )}
                                                </div>
                                                <div className="flex flex-wrap gap-2">
                                                    {invite.invite_path && (
                                                        <>
                                                            <Link
                                                                className="inline-flex min-h-10 items-center rounded-lg border border-line bg-surface px-3 text-sm font-semibold hover:bg-neutral-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                                                href={invite.invite_path}
                                                            >
                                                                Open link
                                                            </Link>
                                                            <button
                                                                className="min-h-10 rounded-lg border border-line bg-surface px-3 text-sm font-semibold hover:bg-neutral-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                                                onClick={() => void copyInvite(invite.invite_path!)}
                                                                type="button"
                                                            >
                                                                Copy link
                                                            </button>
                                                            <button
                                                                className="min-h-10 rounded-lg border border-danger/40 px-3 text-sm font-semibold text-danger hover:bg-danger-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-danger"
                                                                onClick={() => {
                                                                    if (
                                                                        window.confirm(
                                                                            `Revoke the invitation for ${invite.email}?`,
                                                                        )
                                                                    )
                                                                        router.delete(
                                                                            `/admin/projects/${project.id}/invitations/${invite.id}`,
                                                                        );
                                                                }}
                                                                type="button"
                                                            >
                                                                Revoke
                                                            </button>
                                                        </>
                                                    )}
                                                    {invite.status === 'expired' && (
                                                        <button
                                                            className="min-h-10 rounded-lg border border-line bg-surface px-3 text-sm font-semibold hover:bg-neutral-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                                            onClick={() =>
                                                                router.post(
                                                                    `/admin/projects/${project.id}/invitations/${invite.id}/resend`,
                                                                )
                                                            }
                                                            type="button"
                                                        >
                                                            Create new link
                                                        </button>
                                                    )}
                                                </div>
                                            </div>
                                        </li>
                                    ))}
                                </ul>
                            )}
                        </section>
                    </div>
                </main>
            </AdminShell>
            <ConfirmActionDialog
                busy={roleChangeBusy}
                busyLabel="Changing role…"
                confirmLabel="Change role"
                confirmTone="primary"
                description={
                    roleChange
                        ? `${roleChange.member.name}'s project role will change from ${roleName(roleChange.member.role)} to ${roleName(roleChange.role)}. ${roleChange.role === 'administrator' ? 'This grants permission to manage project members, invitations, columns, guidance, and tasks.' : 'This removes project administration permissions while keeping their project membership active.'}`
                        : ''
                }
                error=""
                onConfirm={confirmRoleChange}
                onOpenChange={(open) => {
                    if (!open) setRoleChange(null);
                }}
                open={roleChange !== null}
                title={roleChange ? `Change ${roleChange.member.name}'s project role?` : 'Change project role?'}
                triggerRef={roleChangeTriggerRef}
            />
        </>
    );
}

function RemoveMemberForm({
    member,
    members,
    onRemove,
}: {
    member: Member;
    members: Member[];
    onRemove: (member: Member, reassignTo: string) => void;
}) {
    const [reassignTo, setReassignTo] = useState('');
    return (
        <div className="mt-3 flex flex-col gap-2 border-t border-line pt-3 sm:flex-row sm:items-center">
            <label className="min-w-0 flex-1 text-xs font-semibold text-muted" htmlFor={`reassign-${member.id}`}>
                Tasks assigned to this member
                <select
                    className="form-control mt-1 min-h-10 text-sm font-normal"
                    id={`reassign-${member.id}`}
                    onChange={(event) => setReassignTo(event.target.value)}
                    value={reassignTo}
                >
                    <option value="">Clear assignee</option>
                    {members
                        .filter((candidate) => candidate.id !== member.id)
                        .map((candidate) => (
                            <option key={candidate.user_id} value={candidate.user_id}>
                                Reassign to {candidate.name}
                            </option>
                        ))}
                </select>
            </label>
            <button
                className="min-h-10 self-end rounded-lg border border-danger/40 px-3 text-sm font-semibold text-danger hover:bg-danger-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-danger"
                onClick={() => onRemove(member, reassignTo)}
                type="button"
            >
                Remove member
            </button>
        </div>
    );
}
