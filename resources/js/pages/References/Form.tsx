import { Link, useForm } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import type { ClipboardEvent, FormEvent, ReactNode } from 'react';

interface CategoryChoice {
    id: number;
    name: string;
    path: string;
    parent_id: number | null;
}

interface TagChoice {
    id: number;
    name: string;
}

interface ReferenceRecord {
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
    categories: CategoryChoice[];
    tags: TagChoice[];
}

interface Props {
    mode: 'create' | 'edit';
    reference: ReferenceRecord | null;
    categories: CategoryChoice[];
    tags: TagChoice[];
}

interface FormData {
    title: string;
    description: string;
    notes: string;
    source: string;
    attribution: string;
    category_ids: number[];
    tag_ids: number[];
    image: File | null;
}

const MAX_FILE_BYTES = 10 * 1024 * 1024;
const IMAGE_TYPES = new Set(['image/png', 'image/jpeg', 'image/webp', 'image/gif', 'image/bmp', 'image/tiff']);

export default function ReferenceForm({ mode, reference, categories, tags }: Props) {
    const form = useForm<FormData>({
        title: reference?.title ?? '',
        description: reference?.description ?? '',
        notes: reference?.notes ?? '',
        source: reference?.source ?? '',
        attribution: reference?.attribution ?? '',
        category_ids: reference?.categories.map((category) => category.id) ?? [],
        tag_ids: reference?.tags.map((tag) => tag.id) ?? [],
        image: null,
    });
    const fileInput = useRef<HTMLInputElement>(null);
    const objectUrl = useRef<string | null>(null);
    const [previewUrl, setPreviewUrl] = useState(reference?.original_url ?? null);
    const [imageError, setImageError] = useState('');
    const [previewName, setPreviewName] = useState('');

    useEffect(
        () => () => {
            if (objectUrl.current) URL.revokeObjectURL(objectUrl.current);
        },
        [],
    );

    function chooseImage(file: File | null) {
        setImageError('');
        if (!file) return;
        if (!IMAGE_TYPES.has(file.type)) {
            setImageError('Choose a PNG, JPEG, WebP, GIF, BMP, or TIFF image.');
            return;
        }
        if (file.size > MAX_FILE_BYTES) {
            setImageError('Images must be 10 MB or smaller.');
            return;
        }

        if (objectUrl.current) URL.revokeObjectURL(objectUrl.current);
        objectUrl.current = URL.createObjectURL(file);
        setPreviewUrl(objectUrl.current);
        setPreviewName(file.name);
        form.setData('image', file);
    }

    function handlePaste(event: ClipboardEvent<HTMLDivElement>) {
        const imageItem = Array.from(event.clipboardData.items).find((item) => item.type.startsWith('image/'));
        const file = imageItem?.getAsFile() ?? event.clipboardData.files.item(0);
        if (!file) {
            setImageError('The clipboard does not contain an image.');
            return;
        }

        event.preventDefault();
        chooseImage(file);
        if (IMAGE_TYPES.has(file.type) && file.size <= MAX_FILE_BYTES && fileInput.current) {
            const transfer = new DataTransfer();
            transfer.items.add(file);
            fileInput.current.files = transfer.files;
        }
    }

    function toggleId(key: 'category_ids' | 'tag_ids', id: number) {
        const current = form.data[key];
        form.setData(key, current.includes(id) ? current.filter((value) => value !== id) : [...current, id]);
    }

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        if (mode === 'create' && !form.data.image) {
            setImageError('Choose an image or paste one from the clipboard before saving.');
            return;
        }
        setImageError('');
        if (mode === 'create') {
            form.post('/admin/references', { forceFormData: true });
        } else if (reference) {
            form.put(`/admin/references/${reference.id}`, { forceFormData: true });
        }
    }

    return (
        <main className="min-h-screen bg-paper px-5 py-8 text-ink sm:px-8 lg:px-12 lg:py-10">
            <div className="mx-auto max-w-5xl">
                <header className="flex flex-wrap items-center justify-between gap-4">
                    <div>
                        <Link
                            className="text-sm text-muted underline decoration-line underline-offset-4 hover:text-ink"
                            href="/admin"
                        >
                            ← Back to library
                        </Link>
                        <p className="mt-7 text-xs font-semibold tracking-[0.18em] text-muted">REFERENCE DETAILS</p>
                        <h1 className="mt-2 font-serif text-4xl tracking-[-0.045em]">
                            {mode === 'create' ? 'Add a reference' : 'Edit reference'}
                        </h1>
                    </div>
                    <Link
                        className="text-sm text-muted underline decoration-line underline-offset-4 hover:text-ink"
                        href="/admin/taxonomy"
                    >
                        Manage categories and tags
                    </Link>
                </header>

                <form
                    className="mt-9 grid gap-8 lg:grid-cols-[minmax(0,1.35fr)_minmax(280px,0.65fr)]"
                    onSubmit={submit}
                >
                    <section
                        className="space-y-6 rounded-2xl border border-line bg-surface p-5 sm:p-7"
                        aria-labelledby="details-title"
                    >
                        <div>
                            <h2 id="details-title" className="text-lg font-semibold">
                                Reference details
                            </h2>
                            <p className="mt-1 text-sm text-muted">Capture the useful context while it is fresh.</p>
                        </div>

                        <Field label="Title" error={form.errors.title}>
                            <input
                                autoComplete="off"
                                className="form-control"
                                maxLength={200}
                                name="title"
                                onChange={(event) => form.setData('title', event.target.value)}
                                required
                                value={form.data.title}
                            />
                        </Field>
                        <Field label="Description" error={form.errors.description}>
                            <textarea
                                className="form-control min-h-28 resize-y"
                                maxLength={10000}
                                name="description"
                                onChange={(event) => form.setData('description', event.target.value)}
                                placeholder="What should an AI or teammate notice about this reference?"
                                value={form.data.description}
                            />
                        </Field>
                        <Field label="Notes" error={form.errors.notes}>
                            <textarea
                                className="form-control min-h-24 resize-y"
                                maxLength={20000}
                                name="notes"
                                onChange={(event) => form.setData('notes', event.target.value)}
                                placeholder="Optional implementation details or ideas to reuse."
                                value={form.data.notes}
                            />
                        </Field>

                        <div className="grid gap-5 sm:grid-cols-2">
                            <Field label="Source" error={form.errors.source}>
                                <input
                                    className="form-control"
                                    maxLength={2000}
                                    name="source"
                                    onChange={(event) => form.setData('source', event.target.value)}
                                    placeholder="URL or publication"
                                    value={form.data.source}
                                />
                            </Field>
                            <Field label="Attribution" error={form.errors.attribution}>
                                <input
                                    className="form-control"
                                    maxLength={255}
                                    name="attribution"
                                    onChange={(event) => form.setData('attribution', event.target.value)}
                                    placeholder="Creator or rights note"
                                    value={form.data.attribution}
                                />
                            </Field>
                        </div>

                        <Field label="Categories" error={form.errors.category_ids}>
                            {categories.length === 0 ? (
                                <p className="text-sm text-muted">
                                    No categories yet. Add a category from the organization page.
                                </p>
                            ) : (
                                <div className="grid gap-2 sm:grid-cols-2">
                                    {categories.map((category) => (
                                        <label
                                            className="flex items-start gap-2 rounded-lg border border-line px-3 py-2.5 text-sm"
                                            key={category.id}
                                        >
                                            <input
                                                checked={form.data.category_ids.includes(category.id)}
                                                className="mt-0.5 accent-[#373a34]"
                                                onChange={() => toggleId('category_ids', category.id)}
                                                type="checkbox"
                                            />
                                            <span>{category.path}</span>
                                        </label>
                                    ))}
                                </div>
                            )}
                        </Field>
                        <Field label="Tags" error={form.errors.tag_ids}>
                            {tags.length === 0 ? (
                                <p className="text-sm text-muted">No tags yet. Add tags from the organization page.</p>
                            ) : (
                                <div className="flex flex-wrap gap-2">
                                    {tags.map((tag) => (
                                        <label
                                            className="inline-flex items-center gap-2 rounded-full border border-line px-3 py-2 text-sm"
                                            key={tag.id}
                                        >
                                            <input
                                                checked={form.data.tag_ids.includes(tag.id)}
                                                className="accent-[#373a34]"
                                                onChange={() => toggleId('tag_ids', tag.id)}
                                                type="checkbox"
                                            />
                                            {tag.name}
                                        </label>
                                    ))}
                                </div>
                            )}
                        </Field>
                    </section>

                    <aside className="space-y-5">
                        <section
                            className="rounded-2xl border border-line bg-surface p-5 sm:p-6"
                            aria-labelledby="image-title"
                        >
                            <div>
                                <h2 id="image-title" className="text-lg font-semibold">
                                    Screenshot image
                                </h2>
                                <p className="mt-1 text-sm leading-6 text-muted">
                                    Choose a file or focus the paste area and press Ctrl/⌘+V.
                                </p>
                            </div>

                            <div
                                className="mt-5 rounded-xl border border-dashed border-[#aaa99f] bg-[#f7f6f2] p-3 outline-none focus-visible:ring-2 focus-visible:ring-ink"
                                onPaste={handlePaste}
                                role="group"
                                tabIndex={0}
                                aria-label="Image preview and clipboard paste area"
                            >
                                {previewUrl ? (
                                    <img
                                        alt="Selected screenshot preview"
                                        className="max-h-80 w-full rounded-lg object-contain"
                                        src={previewUrl}
                                    />
                                ) : (
                                    <div className="grid min-h-48 place-items-center rounded-lg bg-[#eeede8] px-5 text-center text-sm text-muted">
                                        Paste an image here or choose a file below.
                                    </div>
                                )}
                                {previewName && <p className="mt-3 truncate text-xs text-muted">{previewName}</p>}
                            </div>

                            <label className="mt-4 block text-sm font-medium" htmlFor="reference-image">
                                Choose image
                            </label>
                            <input
                                accept="image/png,image/jpeg,image/webp,image/gif,image/bmp,image/tiff"
                                className="mt-2 block w-full rounded-lg border border-line bg-white px-3 py-2 text-sm file:mr-3 file:rounded-md file:border-0 file:bg-[#eeede8] file:px-3 file:py-2 file:text-xs file:font-medium"
                                id="reference-image"
                                name="image"
                                onChange={(event) => chooseImage(event.currentTarget.files?.[0] ?? null)}
                                ref={fileInput}
                                type="file"
                            />
                            <p className="mt-2 text-xs leading-5 text-muted">
                                PNG, JPEG, WebP, GIF, BMP, or TIFF · up to 10 MB
                            </p>
                            {(imageError || form.errors.image) && (
                                <p className="mt-2 text-sm text-red-700" role="alert">
                                    {imageError || form.errors.image}
                                </p>
                            )}
                        </section>

                        {reference && (
                            <section
                                className="rounded-2xl border border-line bg-surface p-5 text-sm"
                                aria-labelledby="metadata-title"
                            >
                                <h2 id="metadata-title" className="font-semibold">
                                    Current image metadata
                                </h2>
                                <dl className="mt-4 grid grid-cols-2 gap-3 text-muted">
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
                                </dl>
                                <p className="mt-3 text-xs leading-5 text-muted">
                                    A new image replaces the original and its single thumbnail together.
                                </p>
                            </section>
                        )}

                        <div className="flex flex-wrap gap-3">
                            <button
                                className="rounded-xl bg-ink px-5 py-3 text-sm font-medium text-white transition hover:bg-[#343630] disabled:cursor-wait disabled:opacity-60"
                                disabled={form.processing}
                                type="submit"
                            >
                                {form.processing ? 'Saving…' : mode === 'create' ? 'Save reference' : 'Save changes'}
                            </button>
                            <Link
                                className="rounded-xl border border-line bg-surface px-5 py-3 text-sm font-medium text-muted hover:text-ink"
                                href={reference ? `/admin/references/${reference.id}` : '/admin'}
                            >
                                Cancel
                            </Link>
                        </div>
                        {Object.keys(form.errors).length > 0 && (
                            <p className="text-sm text-red-700" role="alert">
                                Please review the highlighted fields.
                            </p>
                        )}
                    </aside>
                </form>
            </div>
        </main>
    );
}

function Field({ children, error, label }: { children: ReactNode; error?: string; label: string }) {
    return (
        <div>
            <p className="mb-2 text-sm font-medium">{label}</p>
            {children}
            {error && (
                <p className="mt-1.5 text-sm text-red-700" role="alert">
                    {error}
                </p>
            )}
        </div>
    );
}
