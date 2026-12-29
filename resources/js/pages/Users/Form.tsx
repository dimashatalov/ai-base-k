import { Head, Link, useForm } from '@inertiajs/react';
import { useState } from 'react';
import type { FormEvent, ReactNode } from 'react';

import { AdminShell } from '../../components/AdminShell';

interface UserRecord {
    id: number;
    name: string;
    email: string;
    role: 'administrator' | 'user';
    created_at: string;
    is_primary_admin: boolean;
    can_demote: boolean;
}

interface Props {
    user: string;
    mode: 'create' | 'edit';
    record: UserRecord | null;
}

interface ProfileData {
    name: string;
    email: string;
    role: UserRecord['role'];
}

interface CreateData extends ProfileData {
    password: string;
    password_confirmation: string;
}

interface PasswordData {
    password: string;
    password_confirmation: string;
}

export default function UserForm({ mode, record, user }: Props) {
    const isCreate = mode === 'create';
    const [requestError, setRequestError] = useState('');
    const [savedMessage, setSavedMessage] = useState('');
    const [setPassword, setSetPassword] = useState(false);
    const createForm = useForm<CreateData>(`users/create`, {
        name: '',
        email: '',
        role: 'user',
        password: '',
        password_confirmation: '',
    });
    const profileForm = useForm<ProfileData>(`users/profile/${record?.id ?? 'new'}`, {
        name: record?.name ?? '',
        email: record?.email ?? '',
        role: record?.role ?? 'user',
    });
    const passwordForm = useForm<PasswordData>(`users/password/${record?.id ?? 'new'}`, {
        password: '',
        password_confirmation: '',
    });
    const activeForm = isCreate ? createForm : profileForm;
    const protectedRole = Boolean(record?.is_primary_admin || (record?.role === 'administrator' && !record.can_demote));

    function setName(value: string) {
        if (isCreate) createForm.setData('name', value);
        else profileForm.setData('name', value);
    }

    function setEmail(value: string) {
        if (isCreate) createForm.setData('email', value);
        else profileForm.setData('email', value);
    }

    function setRole(value: ProfileData['role']) {
        if (isCreate) createForm.setData('role', value);
        else profileForm.setData('role', value);
    }

    function focusFirstError(errors: Record<string, string>, fields: string[]) {
        const field = fields.find((name) => errors[name]);
        if (field)
            window.requestAnimationFrame(() => document.querySelector<HTMLElement>(`[name="${field}"]`)?.focus());
    }

    function submitProfile(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        setRequestError('');
        setSavedMessage('');
        if (isCreate) {
            createForm.post('/admin/users', {
                onError: (errors) =>
                    focusFirstError(errors, ['name', 'email', 'role', 'password', 'password_confirmation']),
                onHttpException: () => setRequestError('The user could not be created. Review access and try again.'),
                onSuccess: () => createForm.reset('password', 'password_confirmation'),
            });
        } else if (record) {
            profileForm.put(`/admin/users/${record.id}`, {
                onError: (errors) => focusFirstError(errors, ['name', 'email', 'role']),
                onHttpException: () => setRequestError('The user could not be updated. Review access and try again.'),
                onSuccess: () => setSavedMessage('User details saved.'),
            });
        }
    }

    function submitPassword(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        if (!record) return;
        setRequestError('');
        setSavedMessage('');
        passwordForm.put(`/admin/users/${record.id}/password`, {
            onError: (errors) => focusFirstError(errors, ['password', 'password_confirmation']),
            onHttpException: () => setRequestError('The password could not be changed. Review access and try again.'),
            onSuccess: () => {
                passwordForm.reset();
                setSetPassword(false);
                setSavedMessage('Password updated.');
            },
        });
    }

    return (
        <>
            <Head title={isCreate ? 'Add user' : `Edit ${record?.name ?? 'user'}`} />
            <AdminShell current="users" user={user}>
                <main className="min-w-0 py-8 lg:py-10">
                    <div className="page-container max-w-5xl">
                        <Link
                            className="inline-flex min-h-11 items-center text-sm text-muted underline decoration-line underline-offset-4 hover:text-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                            href="/admin/users"
                        >
                            ← Back to users
                        </Link>
                        <header className="mt-5">
                            <p className="text-xs font-semibold tracking-[0.18em] text-muted">WORKSPACE ACCESS</p>
                            <h1 className="mt-2 break-words font-sans text-4xl tracking-[-0.045em] sm:text-5xl">
                                {isCreate ? 'Add user' : 'Edit user'}
                            </h1>
                            <p className="mt-3 max-w-2xl text-sm leading-6 text-muted">
                                {isCreate
                                    ? 'Create a workspace account and choose its access role.'
                                    : 'Update account details and access. Stored password hashes are never shown.'}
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
                        {savedMessage && (
                            <p
                                className="mt-5 rounded-xl border border-success/30 bg-success-soft px-4 py-3 text-sm text-success"
                                role="status"
                            >
                                {savedMessage}
                            </p>
                        )}

                        <form
                            className="mt-6 rounded-2xl border border-line bg-surface p-5 sm:p-7"
                            onSubmit={submitProfile}
                        >
                            <div className="grid min-w-0 gap-5 lg:grid-cols-2">
                                <Field label="Name" name="name" error={activeForm.errors.name}>
                                    <input
                                        aria-describedby={activeForm.errors.name ? 'name-error' : undefined}
                                        aria-invalid={Boolean(activeForm.errors.name)}
                                        autoComplete="name"
                                        className="form-control mt-1.5 min-h-11"
                                        id="name"
                                        maxLength={120}
                                        name="name"
                                        onChange={(event) => setName(event.target.value)}
                                        required
                                        value={activeForm.data.name}
                                    />
                                </Field>
                                <Field label="Email address" name="email" error={activeForm.errors.email}>
                                    <input
                                        aria-describedby={activeForm.errors.email ? 'email-error' : undefined}
                                        aria-invalid={Boolean(activeForm.errors.email)}
                                        autoComplete="email"
                                        className="form-control mt-1.5 min-h-11"
                                        id="email"
                                        maxLength={255}
                                        name="email"
                                        onChange={(event) => setEmail(event.target.value)}
                                        required
                                        type="email"
                                        value={activeForm.data.email}
                                    />
                                    {record?.is_primary_admin && (
                                        <p className="mt-1.5 text-xs leading-5 text-muted">
                                            This account keeps primary administrator status if its email changes.
                                        </p>
                                    )}
                                </Field>
                                <Field label="Role" name="role" error={activeForm.errors.role}>
                                    <select
                                        aria-describedby={
                                            [
                                                activeForm.errors.role ? 'role-error' : '',
                                                protectedRole ? 'role-protection' : '',
                                            ]
                                                .filter(Boolean)
                                                .join(' ') || undefined
                                        }
                                        aria-invalid={Boolean(activeForm.errors.role)}
                                        className="form-control mt-1.5 min-h-11"
                                        disabled={protectedRole}
                                        id="role"
                                        name="role"
                                        onChange={(event) => setRole(event.target.value as ProfileData['role'])}
                                        value={activeForm.data.role}
                                    >
                                        <option value="administrator">Administrator</option>
                                        <option value="user">User</option>
                                    </select>
                                    <p className="mt-1.5 text-xs leading-5 text-muted">
                                        Administrators can manage workspace users. Users can sign in to the workspace.
                                    </p>
                                    {protectedRole && (
                                        <p className="mt-1 text-xs leading-5 text-warning" id="role-protection">
                                            {record?.is_primary_admin
                                                ? 'The primary administrator cannot be demoted.'
                                                : 'Promote another user to Administrator before changing this role.'}
                                        </p>
                                    )}
                                </Field>
                                {isCreate && (
                                    <div className="rounded-xl border border-line bg-neutral-soft p-4 lg:col-span-2">
                                        <h2 className="font-semibold">Set an initial password</h2>
                                        <p className="mt-1 text-sm leading-6 text-muted">
                                            The password is stored as a hash and is not shown again.
                                        </p>
                                        <div className="mt-4 grid min-w-0 gap-5 sm:grid-cols-2">
                                            <Field label="Password" name="password" error={createForm.errors.password}>
                                                <input
                                                    aria-describedby={
                                                        createForm.errors.password ? 'password-error' : undefined
                                                    }
                                                    aria-invalid={Boolean(createForm.errors.password)}
                                                    autoComplete="new-password"
                                                    className="form-control mt-1.5 min-h-11"
                                                    id="password"
                                                    name="password"
                                                    onChange={(event) =>
                                                        createForm.setData('password', event.target.value)
                                                    }
                                                    required
                                                    type="password"
                                                    value={createForm.data.password}
                                                />
                                            </Field>
                                            <Field
                                                label="Confirm password"
                                                name="password_confirmation"
                                                error={createForm.errors.password_confirmation}
                                            >
                                                <input
                                                    aria-describedby={
                                                        createForm.errors.password_confirmation
                                                            ? 'password_confirmation-error'
                                                            : undefined
                                                    }
                                                    aria-invalid={Boolean(createForm.errors.password_confirmation)}
                                                    autoComplete="new-password"
                                                    className="form-control mt-1.5 min-h-11"
                                                    id="password_confirmation"
                                                    name="password_confirmation"
                                                    onChange={(event) =>
                                                        createForm.setData('password_confirmation', event.target.value)
                                                    }
                                                    required
                                                    type="password"
                                                    value={createForm.data.password_confirmation}
                                                />
                                            </Field>
                                        </div>
                                    </div>
                                )}
                            </div>
                            <div className="mt-7 flex flex-col-reverse gap-3 border-t border-line pt-5 sm:flex-row sm:justify-end">
                                <Link
                                    className="inline-flex min-h-11 items-center justify-center rounded-lg border border-line px-4 py-2 text-sm font-semibold hover:bg-neutral-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                    href="/admin/users"
                                >
                                    Cancel
                                </Link>
                                <button
                                    className="inline-flex min-h-11 items-center justify-center rounded-lg bg-ink px-4 py-2 text-sm font-semibold text-white hover:bg-[#3b3c37] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink disabled:cursor-wait disabled:opacity-60"
                                    disabled={activeForm.processing}
                                    type="submit"
                                >
                                    {activeForm.processing ? 'Saving…' : isCreate ? 'Create user' : 'Save changes'}
                                </button>
                            </div>
                        </form>

                        {!isCreate && record && (
                            <section
                                className="mt-6 rounded-2xl border border-line bg-surface p-5 sm:p-7"
                                aria-labelledby="password-title"
                            >
                                <div className="flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
                                    <div>
                                        <h2 className="text-xl font-semibold" id="password-title">
                                            Password
                                        </h2>
                                        <p className="mt-1 max-w-2xl text-sm leading-6 text-muted">
                                            Password hashes are private. Set a new password without viewing the current
                                            one.
                                        </p>
                                    </div>
                                    {!setPassword && (
                                        <button
                                            className="inline-flex min-h-11 items-center justify-center rounded-lg border border-line px-4 py-2 text-sm font-semibold hover:bg-neutral-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                            onClick={() => setSetPassword(true)}
                                            type="button"
                                        >
                                            Set a new password
                                        </button>
                                    )}
                                </div>
                                {setPassword && (
                                    <form className="mt-5 grid min-w-0 gap-5 sm:grid-cols-2" onSubmit={submitPassword}>
                                        <Field
                                            id="new-password"
                                            label="New password"
                                            name="password"
                                            error={passwordForm.errors.password}
                                        >
                                            <input
                                                aria-describedby={
                                                    passwordForm.errors.password ? 'password-error' : undefined
                                                }
                                                aria-invalid={Boolean(passwordForm.errors.password)}
                                                autoComplete="new-password"
                                                className="form-control mt-1.5 min-h-11"
                                                id="new-password"
                                                name="password"
                                                onChange={(event) =>
                                                    passwordForm.setData('password', event.target.value)
                                                }
                                                required
                                                type="password"
                                                value={passwordForm.data.password}
                                            />
                                        </Field>
                                        <Field
                                            id="new-password_confirmation"
                                            label="Confirm new password"
                                            name="password_confirmation"
                                            error={passwordForm.errors.password_confirmation}
                                        >
                                            <input
                                                aria-describedby={
                                                    passwordForm.errors.password_confirmation
                                                        ? 'password_confirmation-error'
                                                        : undefined
                                                }
                                                aria-invalid={Boolean(passwordForm.errors.password_confirmation)}
                                                autoComplete="new-password"
                                                className="form-control mt-1.5 min-h-11"
                                                id="new-password_confirmation"
                                                name="password_confirmation"
                                                onChange={(event) =>
                                                    passwordForm.setData('password_confirmation', event.target.value)
                                                }
                                                required
                                                type="password"
                                                value={passwordForm.data.password_confirmation}
                                            />
                                        </Field>
                                        <div className="flex flex-col-reverse gap-3 sm:col-span-2 sm:flex-row sm:justify-end">
                                            <button
                                                className="inline-flex min-h-11 items-center justify-center rounded-lg border border-line px-4 py-2 text-sm font-semibold hover:bg-neutral-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                                onClick={() => {
                                                    setSetPassword(false);
                                                    passwordForm.reset();
                                                    passwordForm.clearErrors();
                                                }}
                                                type="button"
                                            >
                                                Cancel
                                            </button>
                                            <button
                                                className="inline-flex min-h-11 items-center justify-center rounded-lg bg-ink px-4 py-2 text-sm font-semibold text-white hover:bg-[#3b3c37] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink disabled:cursor-wait disabled:opacity-60"
                                                disabled={passwordForm.processing}
                                                type="submit"
                                            >
                                                {passwordForm.processing ? 'Updating…' : 'Update password'}
                                            </button>
                                        </div>
                                    </form>
                                )}
                            </section>
                        )}
                    </div>
                </main>
            </AdminShell>
        </>
    );
}

function Field({
    children,
    error,
    id,
    label,
    name,
}: {
    children: ReactNode;
    error?: string;
    id?: string;
    label: string;
    name: string;
}) {
    const fieldId = id ?? name;
    const errorId = `${name}-error`;

    return (
        <div className="min-w-0">
            <label className="text-sm font-medium" htmlFor={fieldId}>
                {label} <span className="text-danger">Required</span>
            </label>
            {children}
            {error && (
                <p className="mt-1.5 text-sm text-danger" id={errorId} role="alert">
                    {error}
                </p>
            )}
        </div>
    );
}
