import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { AdminShell } from '../../components/AdminShell';

interface Props {
    user: string;
}
interface FormData {
    name: string;
}

export default function ProjectForm({ user }: Props) {
    const form = useForm<FormData>({ name: '' });
    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.post('/admin/projects');
    }
    return (
        <>
            <Head title="Create project" />
            <AdminShell current="projects" user={user}>
                <main className="py-8 lg:py-10">
                    <div className="page-container max-w-3xl">
                        <Link
                            className="inline-flex min-h-11 items-center text-sm text-muted underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                            href="/admin/projects"
                        >
                            ← Back to projects
                        </Link>
                        <header className="mt-5">
                            <p className="text-xs font-semibold tracking-[0.18em] text-muted">PROJECT SETUP</p>
                            <h1 className="mt-2 break-words font-sans text-4xl tracking-[-0.045em] sm:text-5xl">
                                Create project
                            </h1>
                            <p className="mt-3 text-sm leading-6 text-muted">
                                You will be the first project administrator. The board starts with Project, To Do, In
                                Process, and Done.
                            </p>
                        </header>
                        <form className="mt-6 rounded-2xl border border-line bg-surface p-5 sm:p-7" onSubmit={submit}>
                            <label className="block text-sm font-semibold" htmlFor="project-name">
                                Project name
                            </label>
                            <input
                                aria-describedby={form.errors.name ? 'project-name-error' : 'project-name-help'}
                                aria-invalid={Boolean(form.errors.name)}
                                autoComplete="off"
                                className="form-control mt-1.5 min-h-11"
                                id="project-name"
                                maxLength={160}
                                name="name"
                                onChange={(event) => form.setData('name', event.target.value)}
                                required
                                value={form.data.name}
                            />
                            <p className="mt-1.5 text-xs text-muted" id="project-name-help">
                                Use a short name your project members will recognize.
                            </p>
                            {form.errors.name && (
                                <p className="mt-1.5 text-sm text-danger" id="project-name-error" role="alert">
                                    {form.errors.name}
                                </p>
                            )}
                            <div className="mt-6 flex flex-col-reverse gap-3 sm:flex-row sm:justify-end">
                                <Link
                                    className="inline-flex min-h-11 items-center justify-center rounded-lg border border-line px-4 text-sm font-semibold hover:bg-neutral-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                    href="/admin/projects"
                                >
                                    Cancel
                                </Link>
                                <button
                                    className="min-h-11 rounded-lg bg-ink px-4 text-sm font-semibold text-white hover:bg-[#3b3c37] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink disabled:opacity-60"
                                    disabled={form.processing}
                                    type="submit"
                                >
                                    {form.processing ? 'Creating project…' : 'Create project'}
                                </button>
                            </div>
                        </form>
                    </div>
                </main>
            </AdminShell>
        </>
    );
}
