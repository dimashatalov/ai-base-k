import { Button } from '@base-ui/react/button';
import { Head, Link, router } from '@inertiajs/react';

interface Choice {
    id: number;
    name: string;
    path?: string;
}

interface ReferenceCard {
    id: number;
    title: string;
    description: string | null;
    thumbnail_url: string;
    categories: Choice[];
    tags: Choice[];
}

interface PaginationLink {
    url: string | null;
    label: string;
    active: boolean;
}

interface Props {
    user: string;
    references: {
        data: ReferenceCard[];
        current_page: number;
        last_page: number;
        links: PaginationLink[];
        total: number;
    };
    category_count: number;
    tag_count: number;
}

function displayPaginationLabel(label: string) {
    return label.replaceAll('&laquo;', '←').replaceAll('&raquo;', '→');
}

export default function LibraryIndex({ user, references, category_count, tag_count }: Props) {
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
                        <Link
                            className="block rounded-xl px-3 py-2.5 text-sm text-muted hover:bg-surface"
                            href="/admin/taxonomy"
                        >
                            Categories and tags
                        </Link>
                    </nav>

                    <div className="mt-auto hidden rounded-2xl border border-line bg-surface p-4 lg:block">
                        <p className="text-xs font-semibold">One place for useful references</p>
                        <p className="mt-2 text-xs leading-5 text-muted">
                            Keep source images, notes, and provenance together so every result stays useful.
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
                        <div className="flex flex-wrap items-end justify-between gap-6">
                            <div className="max-w-3xl">
                                <p className="text-sm font-medium text-muted">A catalogue for ideas worth keeping</p>
                                <h1
                                    id="page-title"
                                    className="mt-3 font-serif text-4xl leading-[1.04] tracking-[-0.045em] sm:text-5xl"
                                >
                                    Your next reference starts here.
                                </h1>
                                <p className="mt-5 max-w-2xl text-base leading-7 text-muted">
                                    Save screenshots with descriptions, sources, categories, and tags. Original images
                                    stay linked to one listing thumbnail.
                                </p>
                            </div>
                            <Link
                                className="rounded-xl bg-ink px-5 py-3 text-sm font-medium text-white transition hover:bg-[#343630] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                href="/admin/references/create"
                            >
                                Add a reference
                            </Link>
                        </div>

                        <div className="mt-9 grid gap-4 sm:grid-cols-3">
                            <div className="rounded-2xl border border-line bg-surface p-5">
                                <p className="text-xs font-medium text-muted">REFERENCES</p>
                                <p className="mt-3 text-2xl font-semibold tracking-tight">{references.total}</p>
                                <p className="mt-2 text-sm leading-6 text-muted">
                                    Saved with original images and metadata.
                                </p>
                            </div>
                            <div className="rounded-2xl border border-line bg-surface p-5">
                                <p className="text-xs font-medium text-muted">CATEGORIES</p>
                                <p className="mt-3 text-2xl font-semibold tracking-tight">{category_count}</p>
                                <p className="mt-2 text-sm leading-6 text-muted">
                                    Nested paths can be changed as the library grows.
                                </p>
                            </div>
                            <div className="rounded-2xl border border-line bg-ink p-5 text-white">
                                <p className="text-xs font-medium tracking-wide text-[#c8c9c1]">TAGS</p>
                                <p className="mt-3 text-2xl font-semibold tracking-tight">{tag_count}</p>
                                <p className="mt-2 text-sm leading-6 text-[#c8c9c1]">
                                    Apply more than one tag to any reference.
                                </p>
                            </div>
                        </div>

                        <div className="mt-12 flex items-center justify-between gap-4">
                            <div>
                                <h2 className="text-xl font-semibold tracking-tight">Latest references</h2>
                                <p className="mt-1 text-sm text-muted">
                                    {references.total} saved item{references.total === 1 ? '' : 's'}
                                </p>
                            </div>
                            <Link
                                className="text-sm font-medium text-muted underline decoration-line underline-offset-4 hover:text-ink"
                                href="/admin/taxonomy"
                            >
                                Manage organization
                            </Link>
                        </div>

                        {references.data.length === 0 ? (
                            <section
                                className="mt-5 rounded-[1.75rem] border border-dashed border-[#c7c8c1] bg-[#f7f6f2] px-6 py-12 text-center sm:px-12"
                                aria-labelledby="empty-title"
                            >
                                <div
                                    className="mx-auto grid h-14 w-14 place-items-center rounded-2xl border border-line bg-surface text-2xl text-muted"
                                    aria-hidden="true"
                                >
                                    ＋
                                </div>
                                <h3 id="empty-title" className="mt-5 text-xl font-semibold tracking-tight">
                                    The library is empty for now
                                </h3>
                                <p className="mx-auto mt-2 max-w-lg text-sm leading-6 text-muted">
                                    Create a reference by selecting an image or pasting one from the clipboard.
                                </p>
                                <Link
                                    className="mt-5 inline-flex rounded-lg bg-ink px-4 py-2.5 text-sm font-medium text-white"
                                    href="/admin/references/create"
                                >
                                    Create the first reference
                                </Link>
                            </section>
                        ) : (
                            <div className="mt-5 grid gap-5 sm:grid-cols-2 xl:grid-cols-3">
                                {references.data.map((reference) => (
                                    <Link
                                        className="group overflow-hidden rounded-2xl border border-line bg-surface transition hover:-translate-y-0.5 hover:shadow-md focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                        href={`/admin/references/${reference.id}`}
                                        key={reference.id}
                                    >
                                        <div className="aspect-[4/3] overflow-hidden bg-[#e6e5df]">
                                            <img
                                                alt=""
                                                className="h-full w-full object-cover transition duration-300 group-hover:scale-[1.02]"
                                                loading="lazy"
                                                src={reference.thumbnail_url}
                                            />
                                        </div>
                                        <div className="p-5">
                                            <h3 className="font-semibold tracking-tight">{reference.title}</h3>
                                            {reference.description && (
                                                <p className="mt-2 line-clamp-3 text-sm leading-6 text-muted">
                                                    {reference.description}
                                                </p>
                                            )}
                                            {reference.categories.length > 0 && (
                                                <p className="mt-4 text-xs text-muted">
                                                    {reference.categories
                                                        .map((category) => category.path ?? category.name)
                                                        .join(' · ')}
                                                </p>
                                            )}
                                            {reference.tags.length > 0 && (
                                                <div className="mt-3 flex flex-wrap gap-2">
                                                    {reference.tags.map((tag) => (
                                                        <span
                                                            className="rounded-full border border-line px-2.5 py-1 text-[11px] text-muted"
                                                            key={tag.id}
                                                        >
                                                            {tag.name}
                                                        </span>
                                                    ))}
                                                </div>
                                            )}
                                        </div>
                                    </Link>
                                ))}
                            </div>
                        )}

                        {references.last_page > 1 && (
                            <nav className="mt-8 flex flex-wrap justify-center gap-2" aria-label="Reference pages">
                                {references.links.map((link, index) =>
                                    link.url ? (
                                        <Link
                                            aria-current={link.active ? 'page' : undefined}
                                            className={`rounded-lg border px-3 py-2 text-sm ${link.active ? 'border-ink bg-ink text-white' : 'border-line bg-surface text-muted hover:text-ink'}`}
                                            href={link.url}
                                            key={`${link.label}-${index}`}
                                        >
                                            {displayPaginationLabel(link.label)}
                                        </Link>
                                    ) : (
                                        <span
                                            className="rounded-lg border border-line px-3 py-2 text-sm text-muted/60"
                                            key={`${link.label}-${index}`}
                                        >
                                            {displayPaginationLabel(link.label)}
                                        </span>
                                    ),
                                )}
                            </nav>
                        )}
                    </section>
                </main>
            </div>
        </>
    );
}
