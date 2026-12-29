import { Head, Link, router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import type { FormEvent } from 'react';

import { AdminShell } from '../../components/AdminShell';
import { ConfirmActionDialog } from '../../components/ConfirmActionDialog';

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
    users: UserRecord[];
    filters: { q: string };
}

export default function UsersIndex({ filters, user, users }: Props) {
    const [query, setQuery] = useState(filters.q);
    const [selectedUser, setSelectedUser] = useState<UserRecord | null>(null);
    const [deleteBusy, setDeleteBusy] = useState(false);
    const [deleteError, setDeleteError] = useState('');
    const deleteTrigger = useRef<HTMLElement>(null);

    useEffect(() => setQuery(filters.q), [filters.q]);

    function search(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        router.get('/admin/users', { q: query.trim() }, { preserveScroll: true, preserveState: true, replace: true });
    }

    function openDeleteDialog(record: UserRecord) {
        setSelectedUser(record);
        setDeleteError('');
    }

    function chooseDelete(button: HTMLButtonElement, record: UserRecord) {
        const details = button.closest('details');
        deleteTrigger.current = details?.querySelector('summary') ?? button;
        details?.removeAttribute('open');
        openDeleteDialog(record);
    }

    function deleteUser() {
        if (!selectedUser) return;
        setDeleteBusy(true);
        setDeleteError('');
        router.delete(`/admin/users/${selectedUser.id}`, {
            onError: (errors) => {
                setDeleteError(errors.user ?? errors.role ?? 'This user could not be deleted. Try again.');
            },
            onFinish: () => setDeleteBusy(false),
            onSuccess: () => {
                setSelectedUser(null);
                setDeleteError('');
            },
        });
    }

    return (
        <>
            <Head title="Users" />
            <AdminShell current="users" user={user}>
                <main className="min-w-0 py-8 lg:py-10">
                    <div className="page-container">
                        <header>
                            <div className="flex min-w-0 flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                                <div className="min-w-0">
                                    <p className="text-xs font-semibold tracking-[0.18em] text-muted">
                                        WORKSPACE ACCESS
                                    </p>
                                    <h1 className="mt-2 break-words font-sans text-4xl tracking-[-0.045em] sm:text-5xl">
                                        Users
                                    </h1>
                                    <p className="mt-3 max-w-2xl text-sm leading-6 text-muted">
                                        Manage access to this workspace.
                                    </p>
                                </div>
                                <Link
                                    className="inline-flex min-h-11 w-full items-center justify-center rounded-lg bg-ink px-4 py-2 text-sm font-semibold text-white hover:bg-[#3b3c37] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink sm:w-auto"
                                    href="/admin/users/create"
                                >
                                    Add user
                                </Link>
                            </div>
                        </header>

                        <section
                            className="mt-7 rounded-2xl border border-line bg-surface p-4 sm:p-6"
                            aria-label="User directory"
                        >
                            <div className="flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                                <div>
                                    <h2 className="text-xl font-semibold">Workspace users</h2>
                                    <p className="mt-1 text-sm text-muted">
                                        {users.length} {users.length === 1 ? 'user' : 'users'}
                                        {filters.q ? ` matching “${filters.q}”` : ''}
                                    </p>
                                </div>
                                <form
                                    className="flex min-w-0 flex-col gap-2 sm:w-full sm:max-w-lg sm:flex-row"
                                    onSubmit={search}
                                    role="search"
                                >
                                    <label className="sr-only" htmlFor="user-search">
                                        Search users by name or email
                                    </label>
                                    <input
                                        className="form-control min-h-11 min-w-0"
                                        id="user-search"
                                        onChange={(event) => setQuery(event.target.value)}
                                        placeholder="Search name or email"
                                        type="search"
                                        value={query}
                                    />
                                    <button
                                        className="inline-flex min-h-11 shrink-0 items-center justify-center rounded-lg border border-line px-4 py-2 text-sm font-semibold hover:bg-neutral-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                        type="submit"
                                    >
                                        Search
                                    </button>
                                    {query.trim() && (
                                        <button
                                            className="inline-flex min-h-11 shrink-0 items-center justify-center rounded-lg px-3 text-sm font-semibold text-info underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                            onClick={() => {
                                                setQuery('');
                                                router.get(
                                                    '/admin/users',
                                                    {},
                                                    { preserveScroll: true, preserveState: true, replace: true },
                                                );
                                            }}
                                            type="button"
                                        >
                                            Clear search
                                        </button>
                                    )}
                                </form>
                            </div>

                            {users.length === 0 ? (
                                <div className="mt-6 rounded-xl border border-dashed border-line bg-neutral-soft px-5 py-10 text-center">
                                    <h3 className="text-base font-semibold">
                                        {filters.q ? 'No users match this search' : 'No users yet'}
                                    </h3>
                                    <p className="mx-auto mt-2 max-w-md text-sm leading-6 text-muted">
                                        {filters.q
                                            ? 'Try another name or email address, or clear the search to see everyone.'
                                            : 'Add a user to grant workspace access.'}
                                    </p>
                                    {filters.q ? (
                                        <button
                                            className="mt-4 inline-flex min-h-11 items-center rounded-lg px-3 text-sm font-semibold text-info underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                            onClick={() => {
                                                setQuery('');
                                                router.get(
                                                    '/admin/users',
                                                    {},
                                                    { preserveScroll: true, preserveState: true, replace: true },
                                                );
                                            }}
                                            type="button"
                                        >
                                            Clear search
                                        </button>
                                    ) : (
                                        <Link
                                            className="mt-4 inline-flex min-h-11 items-center rounded-lg bg-ink px-4 text-sm font-semibold text-white focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                            href="/admin/users/create"
                                        >
                                            Add user
                                        </Link>
                                    )}
                                </div>
                            ) : (
                                <>
                                    <div className="mt-5 grid gap-3 lg:hidden">
                                        {users.map((record) => (
                                            <UserCard
                                                key={record.id}
                                                onDelete={(button) => chooseDelete(button, record)}
                                                record={record}
                                            />
                                        ))}
                                    </div>
                                    <div className="mt-5 hidden overflow-hidden rounded-xl border border-line lg:block">
                                        <table className="w-full table-fixed text-left text-sm">
                                            <caption className="sr-only">Workspace users and access roles</caption>
                                            <thead className="bg-neutral-soft text-xs font-semibold uppercase tracking-wide text-muted">
                                                <tr>
                                                    <th className="w-[24%] px-4 py-3" scope="col">
                                                        Name
                                                    </th>
                                                    <th className="w-[30%] px-4 py-3" scope="col">
                                                        Email
                                                    </th>
                                                    <th className="w-[18%] px-4 py-3" scope="col">
                                                        Role
                                                    </th>
                                                    <th className="w-[15%] px-4 py-3" scope="col">
                                                        Created
                                                    </th>
                                                    <th className="w-[13%] px-4 py-3" scope="col">
                                                        Actions
                                                    </th>
                                                </tr>
                                            </thead>
                                            <tbody className="divide-y divide-line">
                                                {users.map((record) => (
                                                    <tr key={record.id}>
                                                        <td className="break-words px-4 py-4 align-top">
                                                            <UserName record={record} />
                                                        </td>
                                                        <td className="break-all px-4 py-4 align-top">
                                                            {record.email}
                                                        </td>
                                                        <td className="px-4 py-4 align-top">
                                                            {roleLabel(record.role)}
                                                        </td>
                                                        <td className="px-4 py-4 align-top text-muted">
                                                            {formatDate(record.created_at)}
                                                        </td>
                                                        <td className="px-4 py-4 align-top">
                                                            <div className="grid justify-items-start gap-2">
                                                                <Link
                                                                    className="inline-flex min-h-10 items-center text-sm font-semibold text-info underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                                                    href={`/admin/users/${record.id}/edit`}
                                                                >
                                                                    Edit
                                                                </Link>
                                                                <DeleteAction
                                                                    onDelete={(button) => chooseDelete(button, record)}
                                                                    record={record}
                                                                />
                                                            </div>
                                                        </td>
                                                    </tr>
                                                ))}
                                            </tbody>
                                        </table>
                                    </div>
                                </>
                            )}
                        </section>
                    </div>
                </main>
            </AdminShell>
            <ConfirmActionDialog
                busy={deleteBusy}
                busyLabel="Deleting…"
                confirmLabel="Delete user"
                description={
                    selectedUser
                        ? `This removes ${selectedUser.name} (${selectedUser.email}) from the workspace. This action cannot be undone.`
                        : ''
                }
                error={deleteError}
                onConfirm={deleteUser}
                onOpenChange={(open) => {
                    if (!open) {
                        setSelectedUser(null);
                        setDeleteError('');
                    }
                }}
                open={Boolean(selectedUser)}
                title={selectedUser ? `Delete ${selectedUser.name}?` : 'Delete user?'}
                triggerRef={deleteTrigger}
            />
        </>
    );
}

function UserCard({ onDelete, record }: { onDelete: (button: HTMLButtonElement) => void; record: UserRecord }) {
    return (
        <article className="min-w-0 rounded-xl border border-line bg-white p-4">
            <div className="min-w-0">
                <UserName record={record} />
                <dl className="mt-4 grid min-w-0 gap-3 text-sm">
                    <div className="min-w-0">
                        <dt className="text-xs font-semibold uppercase tracking-wide text-muted">Email</dt>
                        <dd className="mt-1 break-all">{record.email}</dd>
                    </div>
                    <div className="flex flex-wrap gap-x-8 gap-y-3">
                        <div>
                            <dt className="text-xs font-semibold uppercase tracking-wide text-muted">Role</dt>
                            <dd className="mt-1">{roleLabel(record.role)}</dd>
                        </div>
                        <div>
                            <dt className="text-xs font-semibold uppercase tracking-wide text-muted">Created</dt>
                            <dd className="mt-1">{formatDate(record.created_at)}</dd>
                        </div>
                    </div>
                </dl>
            </div>
            <div className="mt-4 flex flex-wrap items-center gap-x-5 gap-y-2 border-t border-line pt-3">
                <Link
                    className="inline-flex min-h-11 items-center text-sm font-semibold text-info underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                    href={`/admin/users/${record.id}/edit`}
                >
                    Edit
                </Link>
                <DeleteAction onDelete={onDelete} record={record} />
            </div>
        </article>
    );
}

function DeleteAction({ onDelete, record }: { onDelete: (button: HTMLButtonElement) => void; record: UserRecord }) {
    if (record.is_primary_admin) {
        return <span className="text-xs leading-5 text-muted">Primary administrator cannot be deleted</span>;
    }
    if (record.role === 'administrator' && !record.can_demote) {
        return <span className="text-xs leading-5 text-muted">Keep another administrator first</span>;
    }

    return (
        <details
            className="relative"
            onKeyDown={(event) => {
                if (event.key === 'Escape') {
                    event.currentTarget.open = false;
                    event.currentTarget.querySelector('summary')?.focus();
                }
            }}
        >
            <summary
                aria-label={`More actions for ${record.name}`}
                className="inline-flex min-h-11 min-w-11 cursor-pointer list-none items-center justify-center rounded-lg border border-line px-3 text-sm font-semibold hover:bg-neutral-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink [&::-webkit-details-marker]:hidden"
            >
                <span aria-hidden="true">•••</span>
            </summary>
            <div className="absolute right-0 top-full z-10 mt-1 min-w-40 rounded-lg border border-line bg-surface p-1.5 shadow-lg">
                <button
                    aria-label={`Delete ${record.name}`}
                    className="inline-flex min-h-11 w-full items-center rounded-md px-3 text-left text-sm font-semibold text-danger hover:bg-danger-soft focus-visible:outline-2 focus-visible:outline-offset-[-2px] focus-visible:outline-danger"
                    onClick={(event) => onDelete(event.currentTarget)}
                    type="button"
                >
                    Delete user
                </button>
            </div>
        </details>
    );
}

function UserName({ record }: { record: UserRecord }) {
    return (
        <div className="min-w-0">
            <p className="break-words font-semibold">{record.name}</p>
            {record.is_primary_admin && (
                <span className="mt-1 inline-flex rounded-full border border-info/25 bg-info-soft px-2.5 py-1 text-xs font-semibold text-info">
                    Primary administrator
                </span>
            )}
        </div>
    );
}

function roleLabel(role: UserRecord['role']) {
    return role === 'administrator' ? 'Administrator' : 'User';
}

function formatDate(value: string) {
    const date = new Date(value);
    return Number.isNaN(date.valueOf())
        ? value
        : date.toLocaleDateString(undefined, { year: 'numeric', month: 'short', day: 'numeric' });
}
