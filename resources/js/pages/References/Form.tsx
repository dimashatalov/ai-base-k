import { Head, Link, useForm } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import type { ClipboardEvent, FormEvent, ReactNode } from 'react';

import { AdminShell } from '../../components/AdminShell';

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
    user: string;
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
const FIELD_ORDER: (keyof FormData)[] = [
    'title',
    'description',
    'notes',
    'source',
    'attribution',
    'category_ids',
    'tag_ids',
    'image',
];

export default function ReferenceForm({ categories, mode, reference, tags, user }: Props) {
    const form = useForm<FormData>(`references/${mode}/${reference?.id ?? 'new'}`, {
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
    const errorSummary = useRef<HTMLDivElement>(null);
    const requestError = useRef<HTMLDivElement>(null);
    const objectUrl = useRef<string | null>(null);
    const [previewUrl, setPreviewUrl] = useState(reference?.original_url ?? null);
    const [imageError, setImageError] = useState('');
    const [uploadStatus, setUploadStatus] = useState('');
    const [submitError, setSubmitError] = useState('');

    useEffect(() => {
        if (!form.data.image || objectUrl.current) return;
        objectUrl.current = URL.createObjectURL(form.data.image);
        setPreviewUrl(objectUrl.current);
    }, [form.data.image]);

    useEffect(
        () => () => {
            if (objectUrl.current) URL.revokeObjectURL(objectUrl.current);
        },
        [],
    );

    function chooseImage(file: File | null) {
        setImageError('');
        setUploadStatus('');
        if (!file) return;
        if (!IMAGE_TYPES.has(file.type)) {
            setImageError('This file type is not supported. Choose a PNG, JPEG, WebP, GIF, BMP, or TIFF image.');
            if (fileInput.current) fileInput.current.value = '';
            return;
        }
        if (file.size > MAX_FILE_BYTES) {
            setImageError('This image is larger than 10 MB. Choose a smaller image.');
            if (fileInput.current) fileInput.current.value = '';
            return;
        }

        if (objectUrl.current) URL.revokeObjectURL(objectUrl.current);
        objectUrl.current = URL.createObjectURL(file);
        setPreviewUrl(objectUrl.current);
        form.clearErrors('image');
        form.setData('image', file);
        setUploadStatus(
            `${file.name || 'Clipboard image'} preview updated. The current valid selection is ready to save.`,
        );
    }

    function clearRejectedReplacement() {
        if (objectUrl.current) URL.revokeObjectURL(objectUrl.current);
        objectUrl.current = null;
        if (fileInput.current) fileInput.current.value = '';
        setPreviewUrl(reference?.original_url ?? null);
        setImageError('');
        setUploadStatus('');
        form.setData('image', null);
    }

    function handlePaste(event: ClipboardEvent<HTMLDivElement>) {
        const imageItem = Array.from(event.clipboardData.items).find((item) => item.type.startsWith('image/'));
        const file = imageItem?.getAsFile() ?? event.clipboardData.files.item(0);
        if (!file) {
            setImageError('The clipboard does not contain an image. Choose a file or copy an image first.');
            setUploadStatus('');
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
        form.clearErrors(key);
    }

    function focusFirstInvalid(errors: typeof form.errors) {
        const firstInvalid = FIELD_ORDER.find((field) => errors[field]);
        if (!firstInvalid) return;
        const target = document.getElementById(`reference-${firstInvalid}`);
        window.requestAnimationFrame(() => target?.focus());
    }

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        setSubmitError('');
        if (mode === 'create' && !form.data.image) {
            setImageError('Choose an image or paste one from the clipboard before saving.');
            fileInput.current?.focus();
            return;
        }

        const options = {
            forceFormData: true,
            onSuccess: () => setSubmitError(''),
            onError: (errors: typeof form.errors) => {
                if (mode === 'edit' && errors.image) clearRejectedReplacement();
                setSubmitError('The reference could not be saved. Review the fields and try again.');
                focusFirstInvalid(errors);
            },
            onHttpException: () => {
                setSubmitError('The reference could not be saved. Try again when the service is available.');
                window.requestAnimationFrame(() => requestError.current?.focus());
            },
        };
        if (mode === 'create') {
            form.post('/admin/references', options);
        } else if (reference) {
            form.put(`/admin/references/${reference.id}`, options);
        }
    }

    const errors = FIELD_ORDER.filter((field) => form.errors[field]).map((field) => ({
        id: `reference-${field}`,
        message: form.errors[field],
    }));

    return (
        <>
            <Head title={mode === 'create' ? 'Add a reference' : `Edit ${reference?.title ?? 'reference'}`} />
            <AdminShell current="reference" user={user}>
                <main className="min-w-0 py-8 lg:py-10">
                    <div className="page-container">
                        <header>
                            <Link
                                className="inline-flex min-h-11 items-center text-sm text-muted underline decoration-line underline-offset-4 hover:text-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                href={reference ? `/admin/references/${reference.id}` : '/admin'}
                            >
                                ← {reference ? 'Back to reference' : 'Back to library'}
                            </Link>
                            <p className="mt-5 text-xs font-semibold tracking-[0.18em] text-muted">REFERENCE DETAILS</p>
                            <h1 className="mt-2 break-words font-sans text-4xl tracking-[-0.045em] sm:text-5xl">
                                {mode === 'create' ? 'Add a reference' : 'Edit reference'}
                            </h1>
                            {reference && <p className="mt-2 break-words text-sm text-muted">{reference.title}</p>}
                        </header>

                        {submitError && (
                            <div
                                className="mt-6 rounded-xl border border-danger/30 bg-danger-soft px-4 py-3 text-sm text-danger"
                                ref={requestError}
                                role="alert"
                                tabIndex={-1}
                            >
                                {submitError}
                            </div>
                        )}
                        {errors.length > 1 && (
                            <div
                                className="mt-6 rounded-xl border border-danger/30 bg-danger-soft px-4 py-4 text-sm text-danger"
                                ref={errorSummary}
                                role="alert"
                                tabIndex={-1}
                            >
                                <p className="font-semibold">Please review these fields before saving.</p>
                                <ul className="mt-2 list-inside list-disc space-y-1">
                                    {errors.map((error) => (
                                        <li key={error.id}>
                                            <a className="underline underline-offset-2" href={`#${error.id}`}>
                                                {error.message}
                                            </a>
                                        </li>
                                    ))}
                                </ul>
                            </div>
                        )}

                        <form
                            className="mt-7 grid min-w-0 gap-6 lg:grid-cols-[minmax(0,1.35fr)_minmax(17rem,0.65fr)]"
                            onSubmit={submit}
                        >
                            <section
                                className="min-w-0 space-y-6 rounded-2xl border border-line bg-surface p-5 sm:p-7"
                                aria-labelledby="details-title"
                            >
                                <div>
                                    <h2 id="details-title" className="text-lg font-semibold">
                                        Reference details
                                    </h2>
                                    <p className="mt-1 text-sm text-muted">
                                        Capture the useful context while it is fresh.
                                    </p>
                                </div>

                                <Field id="reference-title" label="Title" error={form.errors.title} required>
                                    <input
                                        autoComplete="off"
                                        aria-describedby={fieldDescription(
                                            'reference-title',
                                            undefined,
                                            form.errors.title,
                                        )}
                                        aria-invalid={Boolean(form.errors.title)}
                                        className="form-control min-h-11"
                                        id="reference-title"
                                        maxLength={200}
                                        name="title"
                                        onChange={(event) => {
                                            form.setData('title', event.target.value);
                                            form.clearErrors('title');
                                        }}
                                        required
                                        value={form.data.title}
                                    />
                                </Field>
                                <Field
                                    id="reference-description"
                                    label="Description"
                                    hint="What should an AI or teammate notice about this reference?"
                                    error={form.errors.description}
                                >
                                    <textarea
                                        aria-describedby={fieldDescription(
                                            'reference-description',
                                            true,
                                            form.errors.description,
                                        )}
                                        aria-invalid={Boolean(form.errors.description)}
                                        className="form-control min-h-28 resize-y"
                                        id="reference-description"
                                        maxLength={10000}
                                        name="description"
                                        onChange={(event) => {
                                            form.setData('description', event.target.value);
                                            form.clearErrors('description');
                                        }}
                                        value={form.data.description}
                                    />
                                </Field>
                                <Field
                                    id="reference-notes"
                                    label="Notes"
                                    hint="Optional implementation details or ideas to reuse."
                                    error={form.errors.notes}
                                >
                                    <textarea
                                        aria-describedby={fieldDescription('reference-notes', true, form.errors.notes)}
                                        aria-invalid={Boolean(form.errors.notes)}
                                        className="form-control min-h-24 resize-y"
                                        id="reference-notes"
                                        maxLength={20000}
                                        name="notes"
                                        onChange={(event) => {
                                            form.setData('notes', event.target.value);
                                            form.clearErrors('notes');
                                        }}
                                        value={form.data.notes}
                                    />
                                </Field>

                                <div className="grid min-w-0 gap-5 sm:grid-cols-2">
                                    <Field id="reference-source" label="Source" error={form.errors.source}>
                                        <input
                                            aria-describedby={fieldDescription(
                                                'reference-source',
                                                false,
                                                form.errors.source,
                                            )}
                                            aria-invalid={Boolean(form.errors.source)}
                                            className="form-control min-h-11"
                                            id="reference-source"
                                            maxLength={2000}
                                            name="source"
                                            onChange={(event) => {
                                                form.setData('source', event.target.value);
                                                form.clearErrors('source');
                                            }}
                                            placeholder="URL or publication"
                                            value={form.data.source}
                                        />
                                    </Field>
                                    <Field
                                        id="reference-attribution"
                                        label="Attribution"
                                        error={form.errors.attribution}
                                    >
                                        <input
                                            aria-describedby={fieldDescription(
                                                'reference-attribution',
                                                false,
                                                form.errors.attribution,
                                            )}
                                            aria-invalid={Boolean(form.errors.attribution)}
                                            className="form-control min-h-11"
                                            id="reference-attribution"
                                            maxLength={255}
                                            name="attribution"
                                            onChange={(event) => {
                                                form.setData('attribution', event.target.value);
                                                form.clearErrors('attribution');
                                            }}
                                            placeholder="Creator or rights note"
                                            value={form.data.attribution}
                                        />
                                    </Field>
                                </div>

                                <fieldset
                                    aria-describedby={fieldDescription(
                                        'reference-category_ids',
                                        false,
                                        form.errors.category_ids,
                                    )}
                                    aria-invalid={Boolean(form.errors.category_ids)}
                                    className="min-w-0"
                                    id="reference-category_ids"
                                    tabIndex={-1}
                                >
                                    <legend className="mb-2 text-sm font-medium">Categories</legend>
                                    {categories.length === 0 ? (
                                        <p className="text-sm leading-6 text-muted">
                                            No categories yet. Your other entries will stay saved if you visit{' '}
                                            <Link className="underline underline-offset-2" href="/admin/taxonomy">
                                                Categories and tags
                                            </Link>
                                            .
                                        </p>
                                    ) : (
                                        <div className="grid gap-2 sm:grid-cols-2">
                                            {categories.map((category) => (
                                                <label
                                                    className="flex min-h-11 min-w-0 items-start gap-2 rounded-lg border border-control-line px-3 py-2.5 text-sm focus-within:outline-2 focus-within:outline-offset-2 focus-within:outline-ink"
                                                    key={category.id}
                                                >
                                                    <input
                                                        aria-describedby={fieldDescription(
                                                            'reference-category_ids',
                                                            false,
                                                            form.errors.category_ids,
                                                        )}
                                                        aria-invalid={Boolean(form.errors.category_ids)}
                                                        checked={form.data.category_ids.includes(category.id)}
                                                        className="mt-1 accent-[#373a34]"
                                                        id={`reference-category-${category.id}`}
                                                        onChange={() => toggleId('category_ids', category.id)}
                                                        type="checkbox"
                                                    />
                                                    <span className="min-w-0 break-words">{category.path}</span>
                                                </label>
                                            ))}
                                        </div>
                                    )}
                                    <FieldError id="reference-category_ids" error={form.errors.category_ids} />
                                </fieldset>
                                <fieldset
                                    aria-describedby={fieldDescription('reference-tag_ids', false, form.errors.tag_ids)}
                                    aria-invalid={Boolean(form.errors.tag_ids)}
                                    className="min-w-0"
                                    id="reference-tag_ids"
                                    tabIndex={-1}
                                >
                                    <legend className="mb-2 text-sm font-medium">Tags</legend>
                                    {tags.length === 0 ? (
                                        <p className="text-sm leading-6 text-muted">
                                            No tags yet. Your other entries will stay saved if you visit{' '}
                                            <Link className="underline underline-offset-2" href="/admin/taxonomy">
                                                Categories and tags
                                            </Link>
                                            .
                                        </p>
                                    ) : (
                                        <div className="flex min-w-0 flex-wrap gap-2">
                                            {tags.map((tag) => (
                                                <label
                                                    className="inline-flex min-h-11 max-w-full items-center gap-2 rounded-full border border-control-line px-3 py-2 text-sm focus-within:outline-2 focus-within:outline-offset-2 focus-within:outline-ink"
                                                    key={tag.id}
                                                >
                                                    <input
                                                        aria-describedby={fieldDescription(
                                                            'reference-tag_ids',
                                                            false,
                                                            form.errors.tag_ids,
                                                        )}
                                                        aria-invalid={Boolean(form.errors.tag_ids)}
                                                        checked={form.data.tag_ids.includes(tag.id)}
                                                        className="accent-[#373a34]"
                                                        id={`reference-tag-${tag.id}`}
                                                        onChange={() => toggleId('tag_ids', tag.id)}
                                                        type="checkbox"
                                                    />
                                                    <span className="break-words">{tag.name}</span>
                                                </label>
                                            ))}
                                        </div>
                                    )}
                                    <FieldError id="reference-tag_ids" error={form.errors.tag_ids} />
                                </fieldset>
                            </section>

                            <aside className="min-w-0 space-y-5">
                                <section
                                    className="min-w-0 rounded-2xl border border-line bg-surface p-5 sm:p-6"
                                    aria-labelledby="image-title"
                                >
                                    <h2 id="image-title" className="text-lg font-semibold">
                                        Screenshot image{mode === 'edit' ? ' (optional)' : ''}
                                    </h2>
                                    <p className="mt-1 text-sm leading-6 text-muted">
                                        Choose a file, or focus this area and press Ctrl/⌘+V to paste an image.
                                    </p>

                                    <div
                                        aria-describedby="reference-image-instructions"
                                        aria-label="Image preview and clipboard paste area"
                                        className="mt-5 min-w-0 rounded-xl border border-dashed border-control-line bg-neutral-soft p-3 outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                        onPaste={handlePaste}
                                        role="group"
                                        tabIndex={0}
                                    >
                                        {previewUrl ? (
                                            <img
                                                alt={
                                                    form.data.title
                                                        ? `Preview of ${form.data.title}`
                                                        : 'Selected screenshot preview'
                                                }
                                                className="max-h-80 w-full rounded-lg object-contain"
                                                src={previewUrl}
                                            />
                                        ) : (
                                            <div className="grid min-h-48 place-items-center rounded-lg bg-paper px-5 text-center text-sm text-muted">
                                                Paste an image here or choose a file below.
                                            </div>
                                        )}
                                        {form.data.image && (
                                            <p className="mt-3 break-all text-xs text-muted">
                                                {form.data.image.name || 'Clipboard image'}
                                            </p>
                                        )}
                                    </div>
                                    <p className="sr-only" id="reference-image-instructions">
                                        Focus the preview area and press Control V or Command V to paste an image.
                                    </p>

                                    <label className="mt-4 block text-sm font-medium" htmlFor="reference-image">
                                        {mode === 'edit' ? 'Choose replacement image' : 'Choose image'}
                                        {mode === 'create' && <span className="ml-1 text-danger">Required</span>}
                                    </label>
                                    <input
                                        accept="image/png,image/jpeg,image/webp,image/gif,image/bmp,image/tiff"
                                        aria-describedby={fieldDescription(
                                            'reference-image',
                                            true,
                                            imageError || form.errors.image,
                                        )}
                                        aria-invalid={Boolean(imageError || form.errors.image)}
                                        aria-required={mode === 'create'}
                                        className="mt-2 block min-h-11 w-full rounded-lg border border-control-line bg-white px-3 py-2 text-sm file:mr-3 file:rounded-md file:border-0 file:bg-neutral-soft file:px-3 file:py-2 file:text-xs file:font-medium focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                        id="reference-image"
                                        name="image"
                                        onChange={(event) => chooseImage(event.currentTarget.files?.[0] ?? null)}
                                        required={mode === 'create'}
                                        ref={fileInput}
                                        type="file"
                                    />
                                    <p className="mt-2 text-xs leading-5 text-muted" id="reference-image-hint">
                                        PNG, JPEG, WebP, GIF, BMP, or TIFF · up to 10 MB
                                    </p>
                                    {(imageError || form.errors.image) && (
                                        <p className="mt-2 text-sm text-danger" id="reference-image-error" role="alert">
                                            {imageError || form.errors.image}
                                        </p>
                                    )}
                                    {uploadStatus && (
                                        <p
                                            className="mt-2 rounded-lg border border-success/25 bg-success-soft px-3 py-2 text-sm font-medium text-success"
                                            role="status"
                                            aria-live="polite"
                                        >
                                            {uploadStatus}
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
                                            <dd className="break-words text-right text-ink">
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
                                        </dl>
                                        <p className="mt-3 text-xs leading-5 text-muted">
                                            A new image replaces the original and its single thumbnail together. Leave
                                            this field empty to keep both current assets.
                                        </p>
                                    </section>
                                )}

                                <div className="flex flex-wrap gap-3">
                                    <button
                                        className="inline-flex min-h-11 flex-1 items-center justify-center rounded-xl bg-success px-5 py-3 text-sm font-semibold text-white hover:bg-[#1c4b33] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-success disabled:cursor-wait disabled:opacity-60 sm:flex-none"
                                        disabled={form.processing}
                                        type="submit"
                                    >
                                        {form.processing
                                            ? 'Saving…'
                                            : mode === 'create'
                                              ? 'Save reference'
                                              : 'Save changes'}
                                    </button>
                                    <Link
                                        className="inline-flex min-h-11 flex-1 items-center justify-center rounded-xl border border-line bg-surface px-5 py-3 text-sm font-medium text-muted hover:text-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink sm:flex-none"
                                        href={reference ? `/admin/references/${reference.id}` : '/admin'}
                                    >
                                        Cancel
                                    </Link>
                                </div>
                                {form.processing && (
                                    <p className="text-sm font-medium text-warning" role="status" aria-live="polite">
                                        Saving reference…
                                    </p>
                                )}
                            </aside>
                        </form>
                    </div>
                </main>
            </AdminShell>
        </>
    );
}

function Field({
    children,
    error,
    hint,
    id,
    label,
    required = false,
}: {
    children: ReactNode;
    error?: string;
    hint?: string;
    id: string;
    label: string;
    required?: boolean;
}) {
    return (
        <div className="min-w-0">
            <label className="mb-2 block text-sm font-medium" htmlFor={id}>
                {label}
                {required && <span className="ml-1 text-danger">Required</span>}
            </label>
            {hint && (
                <p className="mb-2 text-xs leading-5 text-muted" id={`${id}-hint`}>
                    {hint}
                </p>
            )}
            {children}
            <FieldError id={id} error={error} />
        </div>
    );
}

function FieldError({ error, id }: { error?: string; id: string }) {
    if (!error) return null;
    return (
        <p className="mt-1.5 text-sm text-danger" id={`${id}-error`} role="alert">
            {error}
        </p>
    );
}

function fieldDescription(id: string, hasHint: boolean | undefined, error?: string) {
    return (
        [hasHint ? `${id}-hint` : undefined, error ? `${id}-error` : undefined].filter(Boolean).join(' ') || undefined
    );
}
