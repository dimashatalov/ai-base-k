import { Dialog } from '@base-ui/react/dialog';
import { Link, router } from '@inertiajs/react';
import { useRef, useState } from 'react';
import type { ReactNode } from 'react';

interface AdminShellProps {
    user: string;
    current: 'library' | 'taxonomy' | 'reference' | 'users' | 'projects' | 'mcp-tokens';
    children: ReactNode;
}

export function AdminShell({ children, current, user }: AdminShellProps) {
    const [menuOpen, setMenuOpen] = useState(false);
    const menuTriggerRef = useRef<HTMLButtonElement>(null);

    const closeMenu = () => {
        setMenuOpen(false);
        window.requestAnimationFrame(() => menuTriggerRef.current?.focus());
    };

    const handleMenuOpenChange = (open: boolean) => {
        setMenuOpen(open);

        if (!open) {
            window.requestAnimationFrame(() => menuTriggerRef.current?.focus());
        }
    };

    return (
        <div className="min-h-screen bg-paper text-ink">
            <header className="sticky top-0 z-30 border-b border-line bg-surface md:hidden">
                <div className="page-container flex min-h-16 items-center justify-between gap-4 py-3">
                    <Brand />
                    <Dialog.Root open={menuOpen} onOpenChange={handleMenuOpenChange}>
                        <Dialog.Trigger
                            aria-label="Open navigation menu"
                            className="inline-flex min-h-11 shrink-0 items-center gap-2 rounded-lg border border-line bg-surface px-3 text-sm font-semibold text-ink hover:bg-neutral-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                            ref={menuTriggerRef}
                        >
                            <span aria-hidden="true" className="text-lg leading-none">
                                ☰
                            </span>
                            Menu
                        </Dialog.Trigger>
                        <Dialog.Portal>
                            <Dialog.Backdrop className="fixed inset-0 z-40 bg-ink/50 transition-opacity duration-150 data-ending-style:opacity-0 data-starting-style:opacity-0" />
                            <Dialog.Popup
                                className="fixed inset-y-0 right-0 z-50 flex w-[min(21rem,88vw)] flex-col border-l border-line bg-surface p-5 text-ink shadow-2xl transition-transform duration-200 data-ending-style:translate-x-full motion-reduce:transition-none"
                                finalFocus={menuTriggerRef}
                                onKeyDown={(event) => {
                                    if (event.key !== 'Escape') {
                                        return;
                                    }

                                    event.preventDefault();
                                    event.stopPropagation();
                                    closeMenu();
                                }}
                            >
                                <div className="flex items-center justify-between gap-4 border-b border-line pb-5">
                                    <div>
                                        <Dialog.Title className="text-base font-semibold">Navigation</Dialog.Title>
                                        <Dialog.Description className="mt-1 text-xs text-muted">
                                            Your reference library and account.
                                        </Dialog.Description>
                                    </div>
                                    <Dialog.Close
                                        aria-label="Close navigation menu"
                                        className="inline-flex min-h-11 min-w-11 items-center justify-center rounded-lg border border-line text-xl leading-none hover:bg-neutral-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                    >
                                        <span aria-hidden="true">×</span>
                                    </Dialog.Close>
                                </div>
                                <nav aria-label="Primary navigation" className="mt-5 grid gap-2">
                                    <NavigationLinks current={current} onNavigate={closeMenu} />
                                </nav>
                                <div className="mt-auto border-t border-line pt-5">
                                    <p className="break-words text-sm font-medium">{user}</p>
                                    <button
                                        className="mt-3 inline-flex min-h-11 w-full items-center justify-center rounded-lg border border-danger/40 bg-danger-soft px-3 py-2 text-sm font-semibold text-danger hover:bg-[#fbe6e4] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-danger"
                                        onClick={() => router.post('/logout')}
                                        type="button"
                                    >
                                        Sign out
                                    </button>
                                </div>
                            </Dialog.Popup>
                        </Dialog.Portal>
                    </Dialog.Root>
                </div>
            </header>

            <aside className="fixed inset-y-0 left-0 z-20 hidden w-60 flex-col border-r border-line bg-surface px-5 py-7 md:flex">
                <p className="px-2 text-[0.7rem] font-semibold uppercase tracking-[0.16em] text-muted">Library</p>
                <nav aria-label="Primary navigation" className="mt-3 grid gap-1.5">
                    <NavigationLinks current={current} />
                </nav>
                <div className="mt-auto border-t border-line pt-5">
                    <p className="break-words text-sm font-medium">{user}</p>
                    <button
                        className="mt-3 inline-flex min-h-11 w-full items-center justify-center rounded-lg border border-danger/40 bg-danger-soft px-3 py-2 text-sm font-semibold text-danger hover:bg-[#fbe6e4] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-danger"
                        onClick={() => router.post('/logout')}
                        type="button"
                    >
                        Sign out
                    </button>
                </div>
            </aside>

            <div className="min-w-0 md:ml-60">
                <header className="hidden border-b border-line bg-surface md:block">
                    <div className="page-container flex min-h-16 items-center py-3">
                        <Brand />
                    </div>
                </header>
                {children}
            </div>
        </div>
    );
}

function Brand() {
    return (
        <Link
            aria-label="AI Base K home"
            className="flex w-fit min-w-0 items-center gap-3 rounded-lg focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-ink"
            href="/admin"
        >
            <span
                aria-hidden="true"
                className="grid h-10 w-10 shrink-0 place-items-center rounded-xl bg-ink text-xs font-semibold tracking-tight text-white"
            >
                ak
            </span>
            <span className="min-w-0">
                <span className="block text-sm font-semibold tracking-[0.12em]">AI BASE K</span>
                <span className="mt-0.5 block text-xs text-muted">Reference library</span>
            </span>
        </Link>
    );
}

function NavigationLinks({ current, onNavigate }: { current: AdminShellProps['current']; onNavigate?: () => void }) {
    const libraryActive = current === 'library' || current === 'reference';

    return (
        <>
            <Link
                aria-current={libraryActive ? 'page' : undefined}
                className={`inline-flex min-h-11 items-center rounded-lg px-3 py-2 text-sm font-semibold transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink ${libraryActive ? 'border border-info/25 bg-info-soft text-info' : 'border border-transparent text-muted hover:bg-neutral-soft hover:text-ink'}`}
                href="/admin"
                onClick={onNavigate}
            >
                Library
            </Link>
            <Link
                aria-current={current === 'taxonomy' ? 'page' : undefined}
                className={`inline-flex min-h-11 items-center rounded-lg px-3 py-2 text-sm font-semibold transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink ${current === 'taxonomy' ? 'border border-info/25 bg-info-soft text-info' : 'border border-transparent text-muted hover:bg-neutral-soft hover:text-ink'}`}
                href="/admin/taxonomy"
                onClick={onNavigate}
            >
                Categories and tags
            </Link>
            <Link
                aria-current={current === 'users' ? 'page' : undefined}
                className={`inline-flex min-h-11 items-center rounded-lg px-3 py-2 text-sm font-semibold transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink ${current === 'users' ? 'border border-info/25 bg-info-soft text-info' : 'border border-transparent text-muted hover:bg-neutral-soft hover:text-ink'}`}
                href="/admin/users"
                onClick={onNavigate}
            >
                Users
            </Link>
            <Link
                aria-current={current === 'projects' ? 'page' : undefined}
                className={`inline-flex min-h-11 items-center rounded-lg px-3 py-2 text-sm font-semibold transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink ${current === 'projects' ? 'border border-info/25 bg-info-soft text-info' : 'border border-transparent text-muted hover:bg-neutral-soft hover:text-ink'}`}
                href="/admin/projects"
                onClick={onNavigate}
            >
                Projects
            </Link>
            <Link
                aria-current={current === 'mcp-tokens' ? 'page' : undefined}
                className={`inline-flex min-h-11 items-center rounded-lg px-3 py-2 text-sm font-semibold transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink ${current === 'mcp-tokens' ? 'border border-info/25 bg-info-soft text-info' : 'border border-transparent text-muted hover:bg-neutral-soft hover:text-ink'}`}
                href="/admin/mcp-tokens"
                onClick={onNavigate}
            >
                MCP access
            </Link>
        </>
    );
}
