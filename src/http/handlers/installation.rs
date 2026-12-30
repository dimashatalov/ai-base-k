use laravel::ai;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::storage;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{PRIMARY_ADMIN_EMAIL, User, UserRole};

const INSTALLATION_FAILURE_MESSAGE: &str = "Installation could not be completed. Review the readiness checks and try again after the required services recover. Passwords were cleared; enter them again before retrying.";

#[derive(Serialize)]
struct ReadinessCheck {
    key: &'static str,
    label: &'static str,
    state: &'static str,
    detail: &'static str,
    required: bool,
}

struct Readiness {
    checks: Vec<ReadinessCheck>,
    can_install: bool,
}

#[derive(Clone, Copy)]
struct ReadinessResults {
    database_ready: bool,
    schema_ready: bool,
    storage_ready: bool,
    embeddings_ready: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct InstallInput {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email_confirmation: String,
    #[validate(required, password(min = 16))]
    password: Password,
    #[validate(required)]
    password_confirmation: String,
}

pub async fn root() -> Redirect {
    if installed().await.unwrap_or(false) {
        Redirect::to("/admin")
    } else {
        Redirect::to("/install")
    }
}

pub async fn show() -> laravel::Result<Response> {
    if installed().await.unwrap_or(false) {
        return Ok(Redirect::to("/login").into_response());
    }
    let readiness = check_readiness().await;
    let prompt = installation_prompt(&readiness.checks);
    Ok(inertia::render(
        "Installation/Index",
        props! {
            "checks" => readiness.checks,
            "can_install" => readiness.can_install,
            "administrator_email" => PRIMARY_ADMIN_EMAIL,
            "prompt" => prompt,
        },
    )
    .into_response())
}

pub async fn store(Valid(input): Valid<InstallInput>) -> laravel::Result<Redirect> {
    match installed().await {
        Ok(true) => return Ok(Redirect::to("/login")),
        Ok(false) => {}
        Err(error) => return installation_failure(error),
    }
    let readiness = check_readiness().await;
    if !readiness.can_install {
        invalid!(installation => "Required database, schema, and image storage checks must be ready before installation.");
    }

    let email = input.email.trim().to_lowercase();
    let confirmation = input.email_confirmation.trim().to_lowercase();
    if email != PRIMARY_ADMIN_EMAIL {
        invalid!(email => "Use the designated primary administrator email.");
    }
    if confirmation != email {
        invalid!(email_confirmation => "Enter the designated primary administrator email again to confirm it.");
    }

    let password = input.password;
    if password.as_str() != input.password_confirmation {
        invalid!(password_confirmation => "The password confirmation does not match.");
    }

    let email = email;
    if let Err(error) = db::transaction(async |_| {
        let administrators = User::query()
            .filter(User::role.eq(UserRole::Administrator.as_str()))
            .order_by(User::id)
            .lock_for_update()
            .get()
            .await?;
        if !administrators.is_empty() {
            return Ok(());
        }

        create!(User {
            name: "Administrator",
            email,
            role: UserRole::Administrator.as_str(),
            is_primary_admin: true,
            email_verified_at: None,
            password: &password,
        })
        .await?;
        Ok(())
    })
    .await
    {
        return installation_failure(error);
    }

    Ok(Redirect::to("/login"))
}

fn installation_failure<T>(error: laravel::Error) -> laravel::Result<T> {
    laravel::report(error);
    invalid!(installation => INSTALLATION_FAILURE_MESSAGE);
}

async fn installed() -> laravel::Result<bool> {
    Ok(User::query()
        .filter(User::role.eq(UserRole::Administrator.as_str()))
        .exists()
        .await?)
}

async fn check_readiness() -> Readiness {
    let database_ready = db::query!("SELECT 1").scalar::<i64>().await.ok().flatten() == Some(1);
    let schema_ready = database_ready
        && db::query!(
            "SELECT COUNT(*) FROM information_schema.tables WHERE table_schema = 'public' AND table_name IN ('users', 'sessions', 'cache', 'jobs', 'library_references', 'categories', 'tags', 'reference_category', 'reference_tag', 'reference_embeddings', 'projects', 'project_members', 'project_invitations', 'project_columns', 'project_context_cards', 'project_tasks', 'project_task_comments', 'project_task_attachments')"
        )
        .scalar::<i64>()
        .await
        .ok()
        .flatten()
        == Some(18);

    let storage_ready = if let Ok(disk) = storage::disk("local") {
        let path = format!("installation-check/{}.tmp", uuid::Uuid::new_v4());
        let write_ok = disk.put(&path, b"ai-base-k installation check".to_vec()).await.is_ok();
        let delete_ok = if write_ok {
            disk.delete(&path).await.is_ok()
        } else {
            false
        };
        write_ok && delete_ok
    } else {
        false
    };
    let embeddings_ready = ai::embed("search_query: ai-base-k installation check")
        .dimensions(768)
        .for_query()
        .await
        .is_ok();

    summarize_readiness(ReadinessResults {
        database_ready,
        schema_ready,
        storage_ready,
        embeddings_ready,
    })
}

fn summarize_readiness(results: ReadinessResults) -> Readiness {
    let checks = vec![
        ReadinessCheck {
            key: "database",
            label: "PostgreSQL connection",
            state: if results.database_ready { "ready" } else { "blocked" },
            detail: if results.database_ready {
                "Database connection is available."
            } else {
                "The database could not be reached. Check the local PostgreSQL service and retry."
            },
            required: true,
        },
        ReadinessCheck {
            key: "schema",
            label: "Database schema",
            state: if results.schema_ready { "ready" } else { "blocked" },
            detail: if results.schema_ready {
                "The account schema is ready."
            } else {
                "Required migrations are missing or unavailable. Apply the documented migrations, then retry."
            },
            required: true,
        },
        ReadinessCheck {
            key: "storage",
            label: "Image storage",
            state: if results.storage_ready { "ready" } else { "blocked" },
            detail: if results.storage_ready {
                "The configured image storage can write and remove a temporary check file."
            } else {
                "Image storage is not writable. Check the configured local storage volume and retry."
            },
            required: true,
        },
        ReadinessCheck {
            key: "semantic-search",
            label: "Semantic embedding service",
            state: if results.embeddings_ready { "ready" } else { "degraded" },
            detail: if results.embeddings_ready {
                "Ollama and the configured embedding model responded."
            } else {
                "Semantic search is temporarily unavailable. Exact search remains available; retry after Ollama and its model are ready."
            },
            required: false,
        },
    ];
    let can_install = results.database_ready && results.schema_ready && results.storage_ready;
    Readiness { checks, can_install }
}

fn installation_prompt(checks: &[ReadinessCheck]) -> String {
    let checklist = checks
        .iter()
        .map(|check| format!("- {}: {}", check.label, check.detail))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "Help me install AI Base K safely. Installation is not complete. Review these readiness results:\n{checklist}\n\nGuide me through checking local PostgreSQL, required application migrations, writable image storage, and the local Ollama/Nomic semantic embedding service. Keep exact text and metadata search usable if semantic search is offline. Do not ask me to reveal passwords, tokens, private keys, environment values, database connection strings, or raw logs. Do not run destructive reset commands or configure a public Cloudflare tunnel. Explain each safe local remediation step before suggesting it."
    )
}

#[cfg(test)]
mod tests {
    use super::{ReadinessResults, installation_prompt, summarize_readiness};

    #[test]
    fn required_readiness_checks_block_installation_and_embedding_degradation_does_not() {
        let failures = [
            (
                "database",
                "Check the local PostgreSQL service and retry.",
                ReadinessResults {
                    database_ready: false,
                    schema_ready: true,
                    storage_ready: true,
                    embeddings_ready: true,
                },
            ),
            (
                "schema",
                "Apply the documented migrations, then retry.",
                ReadinessResults {
                    database_ready: true,
                    schema_ready: false,
                    storage_ready: true,
                    embeddings_ready: true,
                },
            ),
            (
                "storage",
                "Check the configured local storage volume and retry.",
                ReadinessResults {
                    database_ready: true,
                    schema_ready: true,
                    storage_ready: false,
                    embeddings_ready: true,
                },
            ),
        ];

        for (key, expected_detail, results) in failures {
            let readiness = summarize_readiness(results);
            assert!(!readiness.can_install, "{key} must block installation");
            let failed_check = readiness.checks.iter().find(|check| check.key == key).unwrap();
            assert_eq!(failed_check.state, "blocked");
            assert!(failed_check.detail.contains(expected_detail));
        }

        let degraded = summarize_readiness(ReadinessResults {
            database_ready: true,
            schema_ready: true,
            storage_ready: true,
            embeddings_ready: false,
        });
        let embedding_check = degraded
            .checks
            .iter()
            .find(|check| check.key == "semantic-search")
            .unwrap();
        assert!(degraded.can_install);
        assert_eq!(embedding_check.state, "degraded");
        assert!(!embedding_check.required);
        assert!(embedding_check.detail.contains("Exact search remains available"));
    }

    #[test]
    fn readiness_retry_uses_the_latest_probe_results() {
        let blocked = summarize_readiness(ReadinessResults {
            database_ready: true,
            schema_ready: false,
            storage_ready: true,
            embeddings_ready: false,
        });
        let recovered = summarize_readiness(ReadinessResults {
            database_ready: true,
            schema_ready: true,
            storage_ready: true,
            embeddings_ready: true,
        });

        assert!(!blocked.can_install);
        assert_eq!(blocked.checks[1].state, "blocked");
        assert_eq!(blocked.checks[3].state, "degraded");
        assert!(recovered.can_install);
        assert_eq!(recovered.checks[1].state, "ready");
        assert_eq!(recovered.checks[3].state, "ready");
    }

    #[test]
    fn installation_prompt_covers_ready_blocked_and_degraded_states_without_sensitive_values() {
        let modes = [
            summarize_readiness(ReadinessResults {
                database_ready: true,
                schema_ready: true,
                storage_ready: true,
                embeddings_ready: true,
            }),
            summarize_readiness(ReadinessResults {
                database_ready: false,
                schema_ready: false,
                storage_ready: false,
                embeddings_ready: true,
            }),
            summarize_readiness(ReadinessResults {
                database_ready: true,
                schema_ready: true,
                storage_ready: true,
                embeddings_ready: false,
            }),
        ];
        let sentinels = [
            "setup-email-sentinel@example.test",
            "setup-password-sentinel",
            "environment-value-sentinel",
            "token-sentinel",
            "private-key-sentinel",
            "postgres://user:password@database.example.test/app",
            "/home/sentinel/.env",
            "raw-log-sentinel",
        ];

        for readiness in &modes {
            let prompt = installation_prompt(&readiness.checks);
            assert!(prompt.contains("Installation is not complete."));
            assert!(prompt.contains("safe local remediation step"));
            assert!(prompt.contains("Do not ask me to reveal passwords, tokens, private keys, environment values, database connection strings, or raw logs."));
            assert!(prompt.contains("Do not run destructive reset commands or configure a public Cloudflare tunnel."));
            for sentinel in sentinels {
                assert!(!prompt.contains(sentinel), "prompt leaked {sentinel}");
            }
        }

        let blocked_prompt = installation_prompt(&modes[1].checks);
        assert!(blocked_prompt.contains("The database could not be reached"));
        assert!(blocked_prompt.contains("Required migrations are missing or unavailable"));
        assert!(blocked_prompt.contains("Image storage is not writable"));
        let degraded_prompt = installation_prompt(&modes[2].checks);
        assert!(degraded_prompt.contains("Semantic search is temporarily unavailable"));
        assert!(degraded_prompt.contains("Exact search remains available"));
    }
}
