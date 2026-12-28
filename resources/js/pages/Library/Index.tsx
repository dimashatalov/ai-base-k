import { Button } from '@base-ui/react/button';
import { Head, Link, router } from '@inertiajs/react';

interface Props {
    user: string;
}

export default function LibraryIndex({ user }: Props) {
    return (
        <>
            <Head title="Reference library" />
            <div className="min-h-screen bg-paper text-ink lg:grid lg:grid-cols-[250px_minmax(0,1fr)]">
                <aside className="flex border-b border-line bg-[#eeede8] px-5 py-4 lg:min-h-screen lg:flex-col lg:border-b-0 lg:border-r lg:px-6 lg:py-7">
                    <div className="flex items-center gap-3">
                        <span className="grid h-10 w-10 place-items-center rounded-xl bg-ink text-xs font-semibold tracking-tight text-white">
                            ak
                        </span>
                        <div>
                            <p className="text-sm font-semibold tracking-[0.12em]">AI BASE K</p>
                            <p className="mt-0.5 text-xs text-muted">Reference library</p>
                        </div>
                    </div>

                    <nav className="mt-10 hidden space-y-1 lg:block" aria-label="Main navigation">
                        <Link
                            className="flex items-center gap-3 rounded-xl bg-surface px-3 py-2.5 text-sm font-medium shadow-sm"
                            href="/admin"
                            aria-current="page"
                        >
                            <span aria-hidden="true">◫</span>
                            Library
                        </Link>
                        <p className="px-3 pt-5 text-[10px] font-semibold tracking-[0.18em] text-muted">WORKSPACE</p>
                        <span className="block px-3 py-2 text-sm text-muted">Collections</span>
                        <span className="block px-3 py-2 text-sm text-muted">Tags</span>
                    </nav>

                    <div className="mt-auto hidden rounded-2xl border border-line bg-surface p-4 lg:block">
                        <p className="text-xs font-semibold">One place for useful references</p>
                        <p className="mt-2 text-xs leading-5 text-muted">
                            Keep the source image, notes, and provenance together so every result stays useful.
                        </p>
                    </div>
                </aside>

                <main className="min-w-0 px-5 py-8 sm:px-8 lg:px-12 lg:py-10">
                    <header className="mx-auto flex max-w-6xl items-center justify-between gap-5">
                        <div>
                            <p className="text-xs font-semibold tracking-[0.18em] text-muted">YOUR WORKSPACE</p>
                            <p className="mt-1 text-sm font-medium">Reference library</p>
                        </div>
                        <div className="flex items-center gap-3">
                            <span className="hidden text-sm text-muted sm:inline">{user}</span>
                            <Button
                                className="rounded-lg border border-line bg-surface px-3 py-2 text-xs font-medium text-ink transition hover:bg-[#f9f8f4]"
                                onClick={() => router.post('/logout')}
                                type="button"
                            >
                                Sign out
                            </Button>
                        </div>
                    </header>

                    <section className="mx-auto mt-12 max-w-6xl" aria-labelledby="page-title">
                        <div className="max-w-3xl">
                            <p className="text-sm font-medium text-muted">A catalogue for ideas worth keeping</p>
                            <h1
                                id="page-title"
                                className="mt-3 font-serif text-4xl leading-[1.04] tracking-[-0.045em] sm:text-5xl"
                            >
                                Your next reference starts here.
                            </h1>
                            <p className="mt-5 max-w-2xl text-base leading-7 text-muted">
                                Save a screenshot with its description and source. Later, search by words, tags, or the
                                kind of page you want to make.
                            </p>
                        </div>

                        <div className="mt-10 grid gap-4 sm:grid-cols-3">
                            <div className="rounded-2xl border border-line bg-surface p-5">
                                <p className="text-xs font-medium text-muted">LIBRARY</p>
                                <p className="mt-3 text-2xl font-semibold tracking-tight">Ready for its first item</p>
                                <p className="mt-2 text-sm leading-6 text-muted">
                                    Original images and one listing thumbnail will stay linked to each reference.
                                </p>
                            </div>
                            <div className="rounded-2xl border border-line bg-surface p-5">
                                <p className="text-xs font-medium text-muted">ORGANIZATION</p>
                                <p className="mt-3 text-2xl font-semibold tracking-tight">Flexible by design</p>
                                <p className="mt-2 text-sm leading-6 text-muted">
                                    References can belong to nested categories and carry more than one tag.
                                </p>
                            </div>
                            <div className="rounded-2xl border border-line bg-ink p-5 text-white">
                                <p className="text-xs font-medium tracking-wide text-[#c8c9c1]">SEARCH</p>
                                <p className="mt-3 text-2xl font-semibold tracking-tight">Built for context</p>
                                <p className="mt-2 text-sm leading-6 text-[#c8c9c1]">
                                    Exact terms and semantic matches will help surface the right example.
                                </p>
                            </div>
                        </div>

                        <section
                            className="mt-12 rounded-[1.75rem] border border-dashed border-[#c7c8c1] bg-[#f7f6f2] px-6 py-12 text-center sm:px-12"
                            aria-labelledby="empty-title"
                        >
                            <div
                                className="mx-auto grid h-14 w-14 place-items-center rounded-2xl border border-line bg-surface text-2xl text-muted"
                                aria-hidden="true"
                            >
                                ＋
                            </div>
                            <h2 id="empty-title" className="mt-5 text-xl font-semibold tracking-tight">
                                The library is empty for now
                            </h2>
                            <p className="mx-auto mt-2 max-w-lg text-sm leading-6 text-muted">
                                The next implementation step adds screenshot paste, description, source, categories, and
                                tags.
                            </p>
                            <p className="mt-5 text-xs font-medium tracking-wide text-muted">
                                SIGNED IN AS {user.toUpperCase()}
                            </p>
                        </section>
                    </section>
                </main>
            </div>
        </>
    );
}
