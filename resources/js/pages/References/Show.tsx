import { Head, Link, router } from '@inertiajs/react';
import { useRef, useState } from 'react';

import { AdminShell } from '../../components/AdminShell';
import { ConfirmActionDialog } from '../../components/ConfirmActionDialog';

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
    user: string;
}

export default function ReferenceShow({ reference, user }: Props) {
    const deleteTrigger = useRef<HTMLButtonElement>(null);
    const deleteRequestPending = useRef(false);
    const [deleteOpen, setDeleteOpen] = useState(false);
    const [deleting, setDeleting] = useState(false);
    const [deleteError, setDeleteError] = useState('');
    const [imageFailed, setImageFailed] = useState(false);

    function deleteReference() {
        if (deleteRequestPending.current) return;

        deleteRequestPending.current = true;
        setDeleting(true);
        setDeleteError('');
        router.delete(`/admin/references/${reference.id}`, {
            onSuccess: () => setDeleteOpen(false),
            onError: () => setDeleteError('The reference could not be deleted. Try again.'),
            onHttpException: () =>
                setDeleteError('The reference could not be deleted. Try again when the service is available.'),
            onNetworkError: () =>
                setDeleteError(
                    'The request failed before the reference could be deleted. Check your connection and try again.',
                ),
            onFinish: () => {
                deleteRequestPending.current = false;
                setDeleting(false);
            },
        });
    }

    return (
        <>
            <Head title={reference.title} />
            <AdminShell current="reference" user={user}>
                <main className="min-w-0 py-8 lg:py-10">
                    <article className="page-container">
                        <header className="flex min-w-0 flex-col items-start gap-5 sm:flex-row sm:items-end sm:justify-between">
                            <div className="min-w-0 w-full sm:w-auto">
                                <Link
                                    className="inline-flex min-h-11 items-center text-sm text-muted underline decoration-line underline-offset-4 hover:text-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                    href="/admin"
                                >
                                    ← Back to library
                                </Link>
                                <p className="mt-5 text-xs font-semibold tracking-[0.18em] text-muted">
                                    SAVED REFERENCE
                                </p>
                                <h1 className="mt-2 max-w-3xl break-words font-sans text-4xl tracking-[-0.045em] sm:text-5xl">
                                    {reference.title}
                                </h1>
                            </div>
                            <div className="flex w-full flex-wrap gap-3 sm:w-auto sm:shrink-0">
                                <Link
                                    className="inline-flex min-h-11 flex-1 items-center justify-center rounded-xl bg-info px-4 py-2.5 text-sm font-semibold text-white hover:bg-[#1d4968] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-info sm:flex-none"
                                    href={`/admin/references/${reference.id}/edit`}
                                >
                                    Edit reference
                                </Link>
                                <button
                                    className="inline-flex min-h-11 flex-1 items-center justify-center rounded-xl border border-danger/45 bg-danger-soft px-4 py-2.5 text-sm font-semibold text-danger hover:bg-[#fbe6e4] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-danger sm:flex-none"
                                    onClick={() => {
                                        setDeleteError('');
                                        setDeleteOpen(true);
                                    }}
                                    ref={deleteTrigger}
                                    type="button"
                                >
                                    Delete reference
                                </button>
                            </div>
                        </header>

                        <div className="mt-8 grid min-w-0 gap-6 lg:grid-cols-[minmax(0,1.35fr)_minmax(18rem,0.65fr)] lg:gap-8">
                            <section
                                className="min-w-0 overflow-hidden rounded-2xl border border-line bg-neutral-soft p-3"
                                aria-label="Original screenshot"
                            >
                                {imageFailed ? (
                                    <div className="grid min-h-64 place-items-center rounded-xl bg-surface px-5 py-8 text-center">
                                        <div>
                                            <h2 className="font-semibold">Original image could not be loaded</h2>
                                            <p className="mt-2 text-sm leading-6 text-muted">
                                                Retry the original image or download the stored original file.
                                            </p>
                                            <div className="mt-4 flex flex-wrap justify-center gap-3">
                                                <button
                                                    className="inline-flex min-h-11 items-center rounded-lg border border-line px-4 py-2 text-sm font-medium hover:bg-neutral-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                                    onClick={() => setImageFailed(false)}
                                                    type="button"
                                                >
                                                    Retry image
                                                </button>
                                                <a
                                                    className="inline-flex min-h-11 items-center rounded-lg bg-info px-4 py-2 text-sm font-semibold text-white hover:bg-[#1d4968] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-info"
                                                    download
                                                    href={reference.original_url}
                                                >
                                                    Download original
                                                </a>
                                            </div>
                                        </div>
                                    </div>
                                ) : (
                                    <img
                                        alt={reference.title}
                                        className="max-h-[78vh] w-full rounded-xl object-contain"
                                        onError={() => setImageFailed(true)}
                                        src={reference.original_url}
                                    />
                                )}
                            </section>

                            <aside className="min-w-0 space-y-5">
                                <section className="rounded-2xl border border-line bg-surface p-5 sm:p-6">
                                    <h2 className="text-lg font-semibold">Description</h2>
                                    <p className="mt-3 whitespace-pre-wrap break-words text-sm leading-7 text-muted">
                                        {reference.description || 'No description has been added yet.'}
                                    </p>
                                </section>
                                {reference.notes && (
                                    <section className="rounded-2xl border border-line bg-surface p-5 sm:p-6">
                                        <h2 className="text-lg font-semibold">Notes</h2>
                                        <p className="mt-3 whitespace-pre-wrap break-words text-sm leading-7 text-muted">
                                            {reference.notes}
                                        </p>
                                    </section>
                                )}
                                <section className="rounded-2xl border border-line bg-surface p-5 sm:p-6">
                                    <h2 className="text-lg font-semibold">Categories</h2>
                                    {reference.categories.length > 0 ? (
                                        <ul className="mt-3 space-y-2 text-sm text-muted">
                                            {reference.categories.map((category) => (
                                                <li className="break-words" key={category.id}>
                                                    {category.path || category.name}
                                                </li>
                                            ))}
                                        </ul>
                                    ) : (
                                        <p className="mt-3 text-sm text-muted">No categories have been selected.</p>
                                    )}
                                </section>
                                <section className="rounded-2xl border border-line bg-surface p-5 sm:p-6">
                                    <h2 className="text-lg font-semibold">Tags</h2>
                                    {reference.tags.length > 0 ? (
                                        <ul className="mt-3 flex flex-wrap gap-2">
                                            {reference.tags.map((tag) => (
                                                <li
                                                    className="max-w-full break-words rounded-full border border-line px-3 py-1.5 text-xs text-muted"
                                                    key={tag.id}
                                                >
                                                    {tag.name}
                                                </li>
                                            ))}
                                        </ul>
                                    ) : (
                                        <p className="mt-3 text-sm text-muted">No tags have been selected.</p>
                                    )}
                                </section>
                                {(reference.source || reference.attribution) && (
                                    <section className="rounded-2xl border border-line bg-surface p-5 sm:p-6">
                                        <h2 className="text-lg font-semibold">Source and attribution</h2>
                                        {reference.source && (
                                            <p className="mt-3 break-words text-sm leading-6 text-muted">
                                                {reference.source}
                                            </p>
                                        )}
                                        {reference.attribution && (
                                            <p className="mt-2 break-words text-sm leading-6 text-muted">
                                                {reference.attribution}
                                            </p>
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
                                        <dd className="break-words text-right text-ink">
                                            {reference.image_content_type}
                                        </dd>
                                        <dt>Original size</dt>
                                        <dd className="text-right text-ink">
                                            {(reference.image_size_bytes / 1024 / 1024).toFixed(2)} MB
                                        </dd>
                                        <dt>Listing image</dt>
                                        <dd className="text-right text-ink">One thumbnail</dd>
                                    </dl>
                                    <a
                                        className="mt-4 inline-flex min-h-11 items-center text-sm font-medium text-muted underline decoration-line underline-offset-4 hover:text-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                        download
                                        href={reference.original_url}
                                    >
                                        Download original image
                                    </a>
                                </section>
                            </aside>
                        </div>
                    </article>
                </main>
            </AdminShell>
            <ConfirmActionDialog
                busy={deleting}
                busyLabel="Deleting…"
                confirmLabel="Delete reference"
                description={`“${reference.title}” and its stored original image and listing thumbnail will be permanently removed. This cannot be undone.`}
                error={deleteError}
                onConfirm={deleteReference}
                onOpenChange={setDeleteOpen}
                open={deleteOpen}
                title="Delete reference?"
                triggerRef={deleteTrigger}
            />
        </>
    );
}
