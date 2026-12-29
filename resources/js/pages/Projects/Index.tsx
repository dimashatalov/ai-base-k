import { Head, Link, router } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import type { FormEvent } from 'react';

import { AdminShell } from '../../components/AdminShell';

interface ProjectSummary {
    id: number;
    name: string;
    role: 'administrator' | 'member';
    member_count: number;
    updated_at: string;
}

interface Props {
    user: string;
    projects: ProjectSummary[];
    filters: { q: string };
}

export default function ProjectsIndex({ filters, projects, user }: Props) {
    const [query, setQuery] = useState(filters.q);
    useEffect(() => setQuery(filters.q), [filters.q]);

    function search(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        router.get(
            '/admin/projects',
            { q: query.trim() },
            { preserveState: true, preserveScroll: true, replace: true },
        );
    }

    return (
        <>
            <Head title="Projects" />
            <AdminShell current="projects" user={user}>
                <main className="min-w-0 py-8 lg:py-10">
                    <div className="page-container">
                        <header className="flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                            <div>
                                <p className="text-xs font-semibold tracking-[0.18em] text-muted">TEAM WORK</p>
                                <h1 className="mt-2 break-words font-sans text-4xl tracking-[-0.045em] sm:text-5xl">
                                    Projects
                                </h1>
                                <p className="mt-3 max-w-2xl text-sm leading-6 text-muted">
                                    Organize project guidance, tasks, and project access in one board.
                                </p>
                            </div>
                            <Link
                                className="inline-flex min-h-11 items-center justify-center rounded-lg bg-ink px-4 py-2 text-sm font-semibold text-white hover:bg-[#3b3c37] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                href="/admin/projects/create"
                            >
                                Create project
                            </Link>
                        </header>

                        <section
                            aria-label="Project list"
                            className="mt-7 rounded-2xl border border-line bg-surface p-4 sm:p-6"
                        >
                            <form className="flex flex-col gap-2 sm:flex-row" onSubmit={search} role="search">
                                <label className="sr-only" htmlFor="project-search">
                                    Search projects by name
                                </label>
                                <input
                                    className="form-control min-h-11 min-w-0 sm:max-w-lg"
                                    id="project-search"
                                    onChange={(event) => setQuery(event.target.value)}
                                    placeholder="Search project name"
                                    type="search"
                                    value={query}
                                />
                                <button
                                    className="min-h-11 rounded-lg border border-line px-4 text-sm font-semibold hover:bg-neutral-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                    type="submit"
                                >
                                    Search
                                </button>
                                {query.trim() && (
                                    <button
                                        className="min-h-11 rounded-lg px-3 text-sm font-semibold text-info underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                        onClick={() => {
                                            setQuery('');
                                            router.get('/admin/projects', {}, { preserveState: true, replace: true });
                                        }}
                                        type="button"
                                    >
                                        Clear search
                                    </button>
                                )}
                            </form>

                            {projects.length === 0 ? (
                                <div className="mt-6 rounded-xl border border-dashed border-line bg-paper px-5 py-8 text-center">
                                    <h2 className="text-lg font-semibold">
                                        {filters.q ? 'No matching projects' : 'No projects yet'}
                                    </h2>
                                    <p className="mx-auto mt-2 max-w-md text-sm leading-6 text-muted">
                                        {filters.q
                                            ? 'Try another project name or clear the search.'
                                            : 'Create a project to start a board and share its guidance with members.'}
                                    </p>
                                    {!filters.q && (
                                        <Link
                                            className="mt-4 inline-flex min-h-11 items-center rounded-lg bg-ink px-4 text-sm font-semibold text-white focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                            href="/admin/projects/create"
                                        >
                                            Create project
                                        </Link>
                                    )}
                                </div>
                            ) : (
                                <ul className="mt-5 grid gap-3 md:grid-cols-2">
                                    {projects.map((project) => (
                                        <li key={project.id}>
                                            <Link
                                                className="group block min-h-36 rounded-xl border border-line bg-paper p-5 transition-colors hover:border-ink/35 hover:bg-neutral-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                                href={`/admin/projects/${project.id}`}
                                            >
                                                <div className="flex items-start justify-between gap-4">
                                                    <h2 className="break-words text-lg font-semibold group-hover:underline">
                                                        {project.name}
                                                    </h2>
                                                    <span className="shrink-0 rounded-full border border-line bg-surface px-2.5 py-1 text-xs font-medium text-muted">
                                                        {project.role === 'administrator' ? 'Administrator' : 'Member'}
                                                    </span>
                                                </div>
                                                <p className="mt-5 text-sm text-muted">
                                                    {project.member_count}{' '}
                                                    {project.member_count === 1 ? 'member' : 'members'}
                                                </p>
                                                <time
                                                    className="mt-1 block text-xs text-muted"
                                                    dateTime={project.updated_at}
                                                >
                                                    Updated {new Date(project.updated_at).toLocaleString()}
                                                </time>
                                            </Link>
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
