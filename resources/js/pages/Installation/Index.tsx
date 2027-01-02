import { Dialog } from '@base-ui/react/dialog';
import { Head, Link, router, useForm } from '@inertiajs/react';
import { useState } from 'react';
import type { FormEvent } from 'react';

interface Check {
    key: string;
    label: string;
    state: 'ready' | 'blocked' | 'degraded';
    detail: string;
    required: boolean;
}
interface Props {
    checks: Check[];
    can_install: boolean;
    administrator_email: string;
    prompt: string;
}
interface InstallData {
    email: string;
    email_confirmation: string;
    password: string;
    password_confirmation: string;
}

export default function InstallationIndex({ administrator_email, can_install, checks, prompt }: Props) {
    const form = useForm<InstallData>({
        email: administrator_email,
        email_confirmation: '',
        password: '',
        password_confirmation: '',
    });
    const [passwordVisible, setPasswordVisible] = useState(false);
    const [promptOpen, setPromptOpen] = useState(false);
    const [copyState, setCopyState] = useState('');
    const [checking, setChecking] = useState(false);
    const [checkedAt, setCheckedAt] = useState(() => new Date());
    const [requestError, setRequestError] = useState('');

    function install(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        setRequestError('');
        form.post('/install', {
            onError: (errors) => {
                form.reset('password', 'password_confirmation');
                const errorFields = errors as Record<string, string>;
                const firstError = ['email', 'email_confirmation', 'password', 'password_confirmation'].find(
                    (field) => errorFields[field],
                );
                if (firstError) {
                    const inputId = `admin-${firstError.replace('_confirmation', '-confirmation')}`;
                    document.getElementById(inputId)?.focus();
                }
                const installationError = errorFields.installation;
                if (installationError) setRequestError(installationError);
                else
                    setRequestError(
                        'Passwords were cleared after the server rejected the request. Enter them again after reviewing the errors.',
                    );
            },
            onHttpException: () => {
                form.reset('password', 'password_confirmation');
                setRequestError(
                    'Installation could not be completed. Review the readiness checks and try again. Passwords were cleared.',
                );
                return false;
            },
        });
    }

    function runChecks() {
        setChecking(true);
        router.reload({
            onFinish: () => {
                setChecking(false);
                setCheckedAt(new Date());
            },
        });
    }

    async function copyPrompt() {
        setCopyState('');
        try {
            await navigator.clipboard.writeText(prompt);
            setCopyState('Prompt copied.');
        } catch {
            setCopyState('Clipboard access is unavailable. Select and copy the prompt manually.');
        }
    }

    return (
        <>
            <Head title="Install AI Base K" />
            <div className="min-h-screen bg-paper text-ink">
                <header className="border-b border-line bg-surface">
                    <div className="page-container flex min-h-16 items-center gap-3 py-3">
                        <span
                            aria-hidden="true"
                            className="grid h-10 w-10 place-items-center rounded-xl bg-ink text-xs font-semibold tracking-tight text-white"
                        >
                            ak
                        </span>
                        <span>
                            <span className="block text-sm font-semibold tracking-[0.12em]">AI BASE K</span>
                            <span className="mt-0.5 block text-xs text-muted">First-run setup</span>
                        </span>
                    </div>
                </header>
                <main className="page-container max-w-4xl py-8 sm:py-12">
                    <header>
                        <p className="text-xs font-semibold tracking-[0.18em] text-muted">LOCAL INSTALLATION</p>
                        <h1 className="mt-2 break-words font-sans text-4xl tracking-[-0.045em] sm:text-5xl">
                            Install AI Base K
                        </h1>
                        <p className="mt-3 max-w-2xl text-sm leading-6 text-muted">
                            Check the local services, then create the protected primary administrator account. This
                            setup is available only until an administrator exists.
                        </p>
                    </header>

                    {requestError && (
                        <p
                            className="mt-5 rounded-xl border border-danger/30 bg-danger-soft px-4 py-3 text-sm text-danger"
                            role="alert"
                        >
                            {requestError}
                        </p>
                    )}

                    <section
                        aria-labelledby="readiness-heading"
                        className="mt-6 rounded-2xl border border-line bg-surface p-4 sm:p-6"
                    >
                        <div className="flex flex-col gap-3 sm:flex-row sm:items-start sm:justify-between">
                            <div>
                                <h2 className="text-xl font-semibold" id="readiness-heading">
                                    Readiness checks
                                </h2>
                                <p className="mt-1 text-xs text-muted">Last checked {checkedAt.toLocaleTimeString()}</p>
                            </div>
                            <button
                                className="min-h-11 rounded-lg border border-control-line px-3 text-sm font-semibold hover:bg-neutral-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink disabled:cursor-wait disabled:bg-neutral-soft"
                                disabled={checking}
                                onClick={runChecks}
                                type="button"
                            >
                                {checking ? 'Checking services…' : 'Run checks again'}
                            </button>
                        </div>
                        <ul aria-live="polite" className="mt-4 grid gap-3">
                            {checks.map((check) => (
                                <li
                                    className="flex min-w-0 gap-3 rounded-xl border border-line bg-paper p-4"
                                    key={check.key}
                                >
                                    <span aria-hidden="true" className="mt-0.5 text-sm font-bold">
                                        {check.state === 'ready' ? '✓' : check.state === 'blocked' ? '!' : '↻'}
                                    </span>
                                    <div className="min-w-0">
                                        <div className="flex flex-wrap items-baseline gap-x-2 gap-y-1">
                                            <h3 className="font-semibold">{check.label}</h3>
                                            <span
                                                className={`text-xs font-semibold uppercase tracking-wide ${check.state === 'ready' ? 'text-success' : check.state === 'blocked' ? 'text-danger' : 'text-warning'}`}
                                            >
                                                {check.state === 'ready'
                                                    ? 'Ready'
                                                    : check.state === 'blocked'
                                                      ? 'Needs action'
                                                      : 'Degraded'}
                                            </span>
                                            {!check.required && <span className="text-xs text-muted">Optional</span>}
                                        </div>
                                        <p className="mt-1 break-words text-sm leading-6 text-muted">{check.detail}</p>
                                    </div>
                                </li>
                            ))}
                        </ul>
                        {!can_install && (
                            <p className="mt-4 rounded-lg border border-warning/30 bg-warning-soft px-4 py-3 text-sm leading-6 text-warning">
                                Installation is blocked until PostgreSQL, the required account schema, and image storage
                                are ready. Retry after fixing the listed checks.
                            </p>
                        )}
                        {checks.some((check) => check.key === 'semantic-search' && check.state === 'degraded') && (
                            <p className="mt-3 text-sm leading-6 text-muted">
                                Semantic search may be unavailable during setup. Exact catalogue search remains usable,
                                and you can retry the embedding service later.
                            </p>
                        )}
                    </section>

                    <section
                        aria-labelledby="admin-heading"
                        className="mt-5 rounded-2xl border border-line bg-surface p-4 sm:p-6"
                    >
                        <h2 className="text-xl font-semibold" id="admin-heading">
                            Create the primary administrator
                        </h2>
                        <p className="mt-1 text-sm leading-6 text-muted">
                            The primary administrator email is set by the project owner. Enter it again to catch typing
                            mistakes. Passwords are never displayed or included in the AI prompt.
                        </p>
                        <form className="mt-5 grid gap-4 sm:grid-cols-2" onSubmit={install}>
                            <label className="min-w-0 text-sm font-semibold" htmlFor="admin-email">
                                Administrator email
                                <input
                                    aria-describedby={form.errors.email ? 'admin-email-error' : 'admin-email-help'}
                                    aria-invalid={Boolean(form.errors.email)}
                                    autoComplete="username"
                                    className="form-control mt-1 min-h-11"
                                    id="admin-email"
                                    onChange={(event) => form.setData('email', event.target.value)}
                                    readOnly
                                    required
                                    type="email"
                                    value={form.data.email}
                                />
                                {form.errors.email && (
                                    <span
                                        className="mt-1 block text-sm font-normal text-danger"
                                        id="admin-email-error"
                                        role="alert"
                                    >
                                        {form.errors.email}
                                    </span>
                                )}
                                <span
                                    className="mt-1 block text-xs font-normal leading-5 text-muted"
                                    id="admin-email-help"
                                >
                                    This is the protected primary account email.
                                </span>
                            </label>
                            <label className="min-w-0 text-sm font-semibold" htmlFor="admin-email-confirmation">
                                Confirm administrator email
                                <input
                                    aria-describedby={
                                        form.errors.email_confirmation ? 'admin-email-confirmation-error' : undefined
                                    }
                                    aria-invalid={Boolean(form.errors.email_confirmation)}
                                    autoComplete="off"
                                    className="form-control mt-1 min-h-11"
                                    id="admin-email-confirmation"
                                    onChange={(event) => form.setData('email_confirmation', event.target.value)}
                                    required
                                    type="email"
                                    value={form.data.email_confirmation}
                                />
                                {form.errors.email_confirmation && (
                                    <span
                                        className="mt-1 block text-sm font-normal text-danger"
                                        id="admin-email-confirmation-error"
                                        role="alert"
                                    >
                                        {form.errors.email_confirmation}
                                    </span>
                                )}
                            </label>
                            <label className="min-w-0 text-sm font-semibold" htmlFor="admin-password">
                                Password
                                <input
                                    aria-describedby={form.errors.password ? 'admin-password-error' : 'password-help'}
                                    aria-invalid={Boolean(form.errors.password)}
                                    autoComplete="new-password"
                                    className="form-control mt-1 min-h-11"
                                    id="admin-password"
                                    onChange={(event) => form.setData('password', event.target.value)}
                                    required
                                    type={passwordVisible ? 'text' : 'password'}
                                    value={form.data.password}
                                />
                                {form.errors.password && (
                                    <span
                                        className="mt-1 block text-sm font-normal text-danger"
                                        id="admin-password-error"
                                        role="alert"
                                    >
                                        {form.errors.password}
                                    </span>
                                )}
                                <span
                                    className="mt-1 block text-xs font-normal leading-5 text-muted"
                                    id="password-help"
                                >
                                    Use at least 16 characters, matching the current administrator setup policy.
                                </span>
                            </label>
                            <label className="min-w-0 text-sm font-semibold" htmlFor="admin-password-confirmation">
                                Confirm password
                                <input
                                    aria-describedby={
                                        form.errors.password_confirmation
                                            ? 'admin-password-confirmation-error'
                                            : undefined
                                    }
                                    aria-invalid={Boolean(form.errors.password_confirmation)}
                                    autoComplete="new-password"
                                    className="form-control mt-1 min-h-11"
                                    id="admin-password-confirmation"
                                    onChange={(event) => form.setData('password_confirmation', event.target.value)}
                                    required
                                    type={passwordVisible ? 'text' : 'password'}
                                    value={form.data.password_confirmation}
                                />
                                {form.errors.password_confirmation && (
                                    <span
                                        className="mt-1 block text-sm font-normal text-danger"
                                        id="admin-password-confirmation-error"
                                        role="alert"
                                    >
                                        {form.errors.password_confirmation}
                                    </span>
                                )}
                            </label>
                            <div className="sm:col-span-2">
                                <button
                                    aria-pressed={passwordVisible}
                                    className="min-h-10 rounded-lg px-2 text-sm font-semibold text-info underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                    onClick={() => setPasswordVisible((value) => !value)}
                                    type="button"
                                >
                                    {passwordVisible ? 'Hide passwords' : 'Show passwords'}
                                </button>
                            </div>
                            <div className="sm:col-span-2">
                                {!can_install && (
                                    <p className="mb-3 text-sm text-muted">
                                        Install is unavailable while a required readiness check needs action.
                                    </p>
                                )}
                                <button
                                    className="min-h-12 w-full rounded-lg bg-ink px-5 text-sm font-semibold text-white hover:bg-[#3b3c37] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink disabled:cursor-not-allowed disabled:border disabled:border-control-line disabled:bg-neutral-soft disabled:text-ink sm:w-auto"
                                    disabled={!can_install || form.processing}
                                    type="submit"
                                >
                                    {form.processing ? 'Installing…' : 'Install and create administrator'}
                                </button>
                                {form.processing && (
                                    <p className="mt-2 text-sm text-muted" role="status">
                                        Creating the protected administrator account…
                                    </p>
                                )}
                                <Link
                                    className="ml-0 mt-3 inline-flex min-h-11 items-center rounded-lg px-3 text-sm font-semibold text-muted underline underline-offset-4 hover:text-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink sm:ml-2"
                                    href="/login"
                                >
                                    Already installed? Sign in
                                </Link>
                            </div>
                        </form>
                    </section>

                    <Dialog.Root onOpenChange={setPromptOpen} open={promptOpen}>
                        <Dialog.Trigger className="mt-5 min-h-11 rounded-lg border border-control-line bg-surface px-4 text-sm font-semibold hover:bg-neutral-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink">
                            View installation prompt for AI
                        </Dialog.Trigger>
                        <Dialog.Portal>
                            <Dialog.Backdrop className="fixed inset-0 z-40 bg-ink/50" />
                            <Dialog.Popup className="fixed left-1/2 top-1/2 z-50 max-h-[90vh] w-[min(42rem,calc(100vw-2rem))] -translate-x-1/2 -translate-y-1/2 overflow-y-auto rounded-2xl border border-line bg-surface p-5 text-ink shadow-2xl sm:p-7">
                                <Dialog.Title className="text-xl font-semibold">
                                    Installation prompt for AI
                                </Dialog.Title>
                                <Dialog.Description className="mt-1 text-sm leading-6 text-muted">
                                    This prompt contains readiness categories only. It never includes credentials or
                                    environment values.
                                </Dialog.Description>
                                <label className="mt-4 block text-sm font-semibold" htmlFor="installation-prompt">
                                    Prompt
                                    <textarea
                                        className="form-control mt-1 min-h-64 select-text text-xs font-normal leading-5"
                                        id="installation-prompt"
                                        readOnly
                                        value={prompt}
                                    />
                                </label>
                                {copyState && (
                                    <p className="mt-3 text-sm text-muted" role="status">
                                        {copyState}
                                    </p>
                                )}
                                <div className="mt-4 flex flex-col-reverse gap-2 sm:flex-row sm:justify-end">
                                    <Dialog.Close className="min-h-11 rounded-lg border border-line px-4 text-sm font-semibold focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink">
                                        Close
                                    </Dialog.Close>
                                    <button
                                        className="min-h-11 rounded-lg bg-ink px-4 text-sm font-semibold text-white focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                        onClick={() => void copyPrompt()}
                                        type="button"
                                    >
                                        Copy prompt
                                    </button>
                                </div>
                            </Dialog.Popup>
                        </Dialog.Portal>
                    </Dialog.Root>
                </main>
            </div>
        </>
    );
}
