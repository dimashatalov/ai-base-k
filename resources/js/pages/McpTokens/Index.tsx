import { Head, router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';
import type { FormEvent } from 'react';

import { AdminShell } from '../../components/AdminShell';

interface Token {
    id: number;
    name: string;
    created_at: string;
    last_used_at: string | null;
    expires_at: string | null;
}

interface Props {
    user: string;
    tokens: Token[];
}

export default function McpTokensIndex({ tokens, user }: Props) {
    const form = useForm({ name: '' });
    const { flash } = usePage();
    const [copied, setCopied] = useState(false);
    const token = typeof flash.plain_text_token === 'string' ? flash.plain_text_token : null;

    const createToken = (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();
        form.post('/admin/mcp-tokens', {
            onSuccess: () => form.reset(),
        });
    };

    return (
        <>
            <Head title="MCP access" />
            <AdminShell current="mcp-tokens" user={user}>
                <main className="page-container py-8 sm:py-12">
                    <div className="mx-auto max-w-3xl">
                        <header className="mb-8">
                            <p className="text-sm font-semibold text-muted">Account settings</p>
                            <h1 className="mt-2 text-3xl font-semibold tracking-tight">MCP access</h1>
                            <p className="mt-3 max-w-2xl text-sm leading-6 text-muted">
                                Create a user-bound credential for TaskBoard tools. The token grants access only to
                                projects where you are an active member.
                            </p>
                        </header>

                        {token && (
                            <section
                                aria-live="polite"
                                className="mb-8 rounded-xl border border-info/30 bg-info-soft p-5"
                            >
                                <h2 className="text-base font-semibold">Copy your new token now</h2>
                                <p className="mt-2 text-sm leading-6">
                                    This secret is shown once. Store it in your MCP client as the bearer token; it will
                                    not be shown again.
                                </p>
                                <code className="mt-4 block overflow-x-auto rounded-lg border border-line bg-surface p-3 text-sm">
                                    {token}
                                </code>
                                <button
                                    className="mt-4 inline-flex min-h-11 items-center justify-center rounded-lg bg-ink px-4 py-2 text-sm font-semibold text-white hover:bg-[#3b3c37] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                    onClick={() => {
                                        void navigator.clipboard.writeText(token).then(() => setCopied(true));
                                    }}
                                    type="button"
                                >
                                    {copied ? 'Copied' : 'Copy token'}
                                </button>
                            </section>
                        )}

                        <section className="rounded-xl border border-line bg-surface p-5 sm:p-6">
                            <h2 className="text-lg font-semibold">Create a token</h2>
                            <p className="mt-2 text-sm leading-6 text-muted">
                                Each credential has the <code>taskboard:mcp</code> scope. Revoke any token here to stop
                                it from authenticating.
                            </p>
                            <form
                                className="mt-5 grid gap-4 sm:grid-cols-[1fr_auto] sm:items-end"
                                onSubmit={createToken}
                            >
                                <div>
                                    <label className="text-sm font-medium" htmlFor="mcp-token-name">
                                        Token name
                                    </label>
                                    <input
                                        aria-describedby={form.errors.name ? 'mcp-token-name-error' : undefined}
                                        aria-invalid={Boolean(form.errors.name)}
                                        autoComplete="off"
                                        className="form-control mt-1.5 min-h-11 w-full"
                                        id="mcp-token-name"
                                        maxLength={120}
                                        name="name"
                                        onChange={(event) => form.setData('name', event.target.value)}
                                        placeholder="Design agent"
                                        required
                                        value={form.data.name}
                                    />
                                    {form.errors.name && (
                                        <p
                                            className="mt-1.5 text-sm text-danger"
                                            id="mcp-token-name-error"
                                            role="alert"
                                        >
                                            {form.errors.name}
                                        </p>
                                    )}
                                </div>
                                <button
                                    className="inline-flex min-h-11 items-center justify-center rounded-lg bg-ink px-4 py-2 text-sm font-semibold text-white hover:bg-[#3b3c37] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink disabled:cursor-wait disabled:opacity-60"
                                    disabled={form.processing}
                                    type="submit"
                                >
                                    {form.processing ? 'Creating…' : 'Create token'}
                                </button>
                            </form>
                        </section>

                        <section className="mt-8">
                            <h2 className="text-lg font-semibold">Active TaskBoard tokens</h2>
                            {tokens.length === 0 ? (
                                <p className="mt-3 rounded-xl border border-dashed border-line bg-surface px-5 py-8 text-sm text-muted">
                                    No TaskBoard tokens yet. Create one when you are ready to connect an MCP client.
                                </p>
                            ) : (
                                <ul className="mt-4 divide-y divide-line rounded-xl border border-line bg-surface">
                                    {tokens.map((item) => (
                                        <li
                                            className="flex flex-col gap-3 p-4 sm:flex-row sm:items-center sm:justify-between sm:p-5"
                                            key={item.id}
                                        >
                                            <div className="min-w-0">
                                                <p className="break-words font-semibold">{item.name}</p>
                                                <p className="mt-1 text-sm text-muted">
                                                    Created {item.created_at}
                                                    {item.last_used_at
                                                        ? ` · Last used ${item.last_used_at}`
                                                        : ' · Not used yet'}
                                                </p>
                                            </div>
                                            <button
                                                className="inline-flex min-h-11 w-fit items-center justify-center rounded-lg border border-danger/40 bg-danger-soft px-4 py-2 text-sm font-semibold text-danger hover:bg-[#fbe6e4] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-danger"
                                                onClick={() => {
                                                    if (
                                                        window.confirm(
                                                            `Revoke “${item.name}”? MCP clients using it will lose access.`,
                                                        )
                                                    ) {
                                                        router.delete(`/admin/mcp-tokens/${item.id}`);
                                                    }
                                                }}
                                                type="button"
                                            >
                                                Revoke
                                            </button>
                                        </li>
                                    ))}
                                </ul>
                            )}
                        </section>
                    </div>
                </main>
            </AdminShell>
        </>
    );
}
