import { Link, router } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface AdminShellProps {
    user: string;
    current: 'library' | 'taxonomy' | 'reference';
    children: ReactNode;
}

export function AdminShell({ children, current, user }: AdminShellProps) {
    const libraryActive = current === 'library' || current === 'reference';

    return (
        <div className="min-h-screen bg-paper text-ink">
            <header className="border-b border-line bg-surface">
                <div className="mx-auto flex max-w-7xl flex-col gap-4 px-5 py-4 sm:px-8 lg:flex-row lg:items-center lg:justify-between lg:px-12">
                    <Link
                        aria-label="AI Base K home"
                        className="flex w-fit items-center gap-3 rounded-lg focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                        href="/admin"
                    >
                        <span
                            aria-hidden="true"
                            className="grid h-10 w-10 shrink-0 place-items-center rounded-xl bg-ink text-xs font-semibold tracking-tight text-white"
                        >
                            ak
                        </span>
                        <span>
                            <span className="block text-sm font-semibold tracking-[0.12em]">AI BASE K</span>
                            <span className="mt-0.5 block text-xs text-muted">Reference library</span>
                        </span>
                    </Link>

                    <nav className="flex flex-wrap gap-2" aria-label="Primary navigation">
                        <Link
                            aria-current={libraryActive ? 'page' : undefined}
                            className={`inline-flex min-h-11 items-center rounded-lg px-3 py-2 text-sm font-medium focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink ${libraryActive ? 'bg-ink text-white' : 'border border-line bg-surface text-muted hover:text-ink'}`}
                            href="/admin"
                        >
                            Library
                        </Link>
                        <Link
                            aria-current={current === 'taxonomy' ? 'page' : undefined}
                            className={`inline-flex min-h-11 items-center rounded-lg px-3 py-2 text-sm font-medium focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink ${current === 'taxonomy' ? 'bg-ink text-white' : 'border border-line bg-surface text-muted hover:text-ink'}`}
                            href="/admin/taxonomy"
                        >
                            Categories and tags
                        </Link>
                    </nav>

                    <div className="flex min-w-0 items-center justify-between gap-3 sm:justify-end">
                        <span className="min-w-0 break-words text-sm text-muted">{user}</span>
                        <button
                            className="inline-flex min-h-11 shrink-0 items-center rounded-lg border border-line bg-surface px-3 py-2 text-sm font-medium text-ink hover:bg-[#f9f8f4] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                            onClick={() => router.post('/logout')}
                            type="button"
                        >
                            Sign out
                        </button>
                    </div>
                </div>
            </header>
            {children}
        </div>
    );
}
