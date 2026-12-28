import { Head, Link, router } from '@inertiajs/react';

interface Category {
    id: number;
    name: string;
    path: string;
    parent_id: number | null;
}

interface Tag {
    id: number;
    name: string;
}

interface Reference {
    id: number;
    title: string;
    description: string | null;
    notes: string | null;
    source: string | null;
    attribution: string | null;
    original_url: string;
    thumbnail_url: string;
    image_content_type: string;
    image_size_bytes: number;
    image_width: number;
    image_height: number;
    categories: Category[];
    tags: Tag[];
}

interface Props {
    reference: Reference;
}

export default function ReferenceShow({ reference }: Props) {
    function deleteReference() {
        if (window.confirm(`Delete “${reference.title}” and its stored images? This cannot be undone.`)) {
            router.delete(`/admin/references/${reference.id}`);
        }
    }

    return (
        <>
            <Head title={reference.title} />
            <main className="min-h-screen bg-paper px-5 py-8 text-ink sm:px-8 lg:px-12 lg:py-10">
                <article className="mx-auto max-w-6xl">
                    <header className="flex flex-wrap items-center justify-between gap-5">
                        <div>
                            <Link
                                className="text-sm text-muted underline decoration-line underline-offset-4 hover:text-ink"
                                href="/admin"
                            >
                                ← Back to library
                            </Link>
                            <p className="mt-7 text-xs font-semibold tracking-[0.18em] text-muted">SAVED REFERENCE</p>
                            <h1 className="mt-2 max-w-3xl font-serif text-4xl tracking-[-0.045em] sm:text-5xl">
                                {reference.title}
                            </h1>
                        </div>
                        <div className="flex gap-3">
                            <Link
                                className="rounded-xl bg-ink px-4 py-2.5 text-sm font-medium text-white hover:bg-[#343630]"
                                href={`/admin/references/${reference.id}/edit`}
                            >
                                Edit reference
                            </Link>
                            <button
                                className="rounded-xl border border-line bg-surface px-4 py-2.5 text-sm font-medium text-muted hover:text-red-700"
                                onClick={deleteReference}
                                type="button"
                            >
                                Delete
                            </button>
                        </div>
                    </header>

                    <div className="mt-9 grid gap-8 lg:grid-cols-[minmax(0,1.4fr)_minmax(280px,0.6fr)]">
                        <section
                            className="overflow-hidden rounded-2xl border border-line bg-[#eeede8] p-3"
                            aria-label="Original screenshot"
                        >
                            <img
                                alt={reference.title}
                                className="max-h-[78vh] w-full rounded-xl object-contain"
                                src={reference.original_url}
                            />
                        </section>
                        <aside className="space-y-5">
                            <section className="rounded-2xl border border-line bg-surface p-5 sm:p-6">
                                <h2 className="text-lg font-semibold">Description</h2>
                                <p className="mt-3 whitespace-pre-wrap text-sm leading-7 text-muted">
                                    {reference.description || 'No description has been added yet.'}
                                </p>
                            </section>
                            {reference.notes && (
                                <section className="rounded-2xl border border-line bg-surface p-5 sm:p-6">
                                    <h2 className="text-lg font-semibold">Notes</h2>
                                    <p className="mt-3 whitespace-pre-wrap text-sm leading-7 text-muted">
                                        {reference.notes}
                                    </p>
                                </section>
                            )}
                            <section className="rounded-2xl border border-line bg-surface p-5 sm:p-6">
                                <h2 className="text-lg font-semibold">Organization</h2>
                                {reference.categories.length > 0 ? (
                                    <ul className="mt-3 space-y-1.5 text-sm text-muted">
                                        {reference.categories.map((category) => (
                                            <li key={category.id}>{category.path || category.name}</li>
                                        ))}
                                    </ul>
                                ) : (
                                    <p className="mt-3 text-sm text-muted">No categories</p>
                                )}
                                {reference.tags.length > 0 && (
                                    <div className="mt-4 flex flex-wrap gap-2">
                                        {reference.tags.map((tag) => (
                                            <span
                                                className="rounded-full border border-line px-2.5 py-1 text-xs text-muted"
                                                key={tag.id}
                                            >
                                                {tag.name}
                                            </span>
                                        ))}
                                    </div>
                                )}
                            </section>
                            {(reference.source || reference.attribution) && (
                                <section className="rounded-2xl border border-line bg-surface p-5 sm:p-6">
                                    <h2 className="text-lg font-semibold">Source and attribution</h2>
                                    {reference.source && (
                                        <p className="mt-3 break-words text-sm text-muted">{reference.source}</p>
                                    )}
                                    {reference.attribution && (
                                        <p className="mt-2 text-sm text-muted">{reference.attribution}</p>
                                    )}
                                </section>
                            )}
                            <section className="rounded-2xl border border-line bg-surface p-5 sm:p-6">
                                <h2 className="text-lg font-semibold">Image metadata</h2>
                                <dl className="mt-4 grid grid-cols-2 gap-3 text-sm text-muted">
                                    <dt>Dimensions</dt>
                                    <dd className="text-right text-ink">
                                        {reference.image_width} × {reference.image_height}
                                    </dd>
                                    <dt>Format</dt>
                                    <dd className="text-right text-ink">{reference.image_content_type}</dd>
                                    <dt>Original size</dt>
                                    <dd className="text-right text-ink">
                                        {(reference.image_size_bytes / 1024 / 1024).toFixed(2)} MB
                                    </dd>
                                    <dt>Thumbnail</dt>
                                    <dd className="text-right text-ink">One PNG listing image</dd>
                                </dl>
                                <a
                                    className="mt-4 inline-block text-sm font-medium text-muted underline decoration-line underline-offset-4 hover:text-ink"
                                    href={reference.original_url}
                                    download
                                >
                                    Download original image
                                </a>
                            </section>
                        </aside>
                    </div>
                </article>
            </main>
        </>
    );
}
