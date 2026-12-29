import { Head, Link, router, useForm } from '@inertiajs/react';
import { useRef, useState } from 'react';
import type { FormEvent } from 'react';

import { AdminShell } from '../../components/AdminShell';
import { ConfirmActionDialog } from '../../components/ConfirmActionDialog';

interface Category {
    id: number;
    name: string;
    path: string;
    parent_id: number | null;
    reference_count: number;
}

interface Tag {
    id: number;
    name: string;
    reference_count: number;
}

interface Props {
    user: string;
    categories: Category[];
    tags: Tag[];
}

export default function TaxonomyIndex({ categories, tags, user }: Props) {
    const categoryForm = useForm('taxonomy/categories/new', { name: '', parent_id: null as number | null });
    const tagForm = useForm('taxonomy/tags/new', { name: '' });
    const [categoryRequestError, setCategoryRequestError] = useState('');
    const [tagRequestError, setTagRequestError] = useState('');
    const orderedCategories = [...categories].sort((a, b) => a.path.localeCompare(b.path));

    function createCategory(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        setCategoryRequestError('');
        categoryForm.post('/admin/categories', {
            onError: (errors) => {
                const targetId = errors.name
                    ? 'new-category-name'
                    : errors.parent_id
                      ? 'new-category-parent'
                      : undefined;
                if (targetId) window.requestAnimationFrame(() => document.getElementById(targetId)?.focus());
            },
            onHttpException: () => setCategoryRequestError('The category could not be added. Try saving again.'),
            onSuccess: () => categoryForm.reset(),
        });
    }

    function createTag(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        setTagRequestError('');
        tagForm.post('/admin/tags', {
            onError: () => window.requestAnimationFrame(() => document.getElementById('new-tag-name')?.focus()),
            onHttpException: () => setTagRequestError('The tag could not be added. Try saving again.'),
            onSuccess: () => tagForm.reset(),
        });
    }

    return (
        <>
            <Head title="Categories and tags" />
            <AdminShell current="taxonomy" user={user}>
                <main className="min-w-0 py-8 lg:py-10">
                    <div className="page-container">
                        <header>
                            <Link
                                className="inline-flex min-h-11 items-center text-sm text-muted underline decoration-line underline-offset-4 hover:text-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                href="/admin"
                            >
                                ← Back to library
                            </Link>
                            <p className="mt-5 text-xs font-semibold tracking-[0.18em] text-muted">
                                LIBRARY ORGANIZATION
                            </p>
                            <h1 className="mt-2 break-words font-sans text-4xl tracking-[-0.045em] sm:text-5xl">
                                Categories and tags
                            </h1>
                            <p className="mt-4 max-w-2xl text-sm leading-6 text-muted">
                                Build any category tree you need. References can connect to several categories and tags.
                            </p>
                        </header>

                        <div className="mt-7 grid min-w-0 gap-6 xl:grid-cols-2">
                            <section
                                className="min-w-0 rounded-2xl border border-line bg-surface p-5 sm:p-7"
                                aria-labelledby="categories-title"
                            >
                                <div className="flex min-w-0 items-start justify-between gap-4">
                                    <div className="min-w-0">
                                        <h2 id="categories-title" className="text-xl font-semibold">
                                            Categories
                                        </h2>
                                        <p className="mt-1 text-sm leading-6 text-muted">
                                            Parent categories create nested paths.
                                        </p>
                                    </div>
                                    <span
                                        aria-label={`${categories.length} categories`}
                                        className="shrink-0 rounded-full bg-info-soft px-3 py-1 text-xs font-semibold text-info"
                                    >
                                        {categories.length}
                                    </span>
                                </div>

                                <form
                                    className="mt-5 grid min-w-0 gap-3 rounded-xl border border-line bg-neutral-soft p-4 lg:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]"
                                    onSubmit={createCategory}
                                >
                                    <div className="min-w-0">
                                        <label className="text-sm font-medium" htmlFor="new-category-name">
                                            New category <span className="text-danger">Required</span>
                                        </label>
                                        <input
                                            aria-describedby={
                                                categoryForm.errors.name ? 'new-category-name-error' : undefined
                                            }
                                            aria-invalid={Boolean(categoryForm.errors.name)}
                                            className="form-control mt-1.5 min-h-11"
                                            id="new-category-name"
                                            maxLength={120}
                                            onChange={(event) => {
                                                categoryForm.setData('name', event.target.value);
                                                categoryForm.clearErrors('name');
                                            }}
                                            required
                                            value={categoryForm.data.name}
                                        />
                                        {categoryForm.errors.name && (
                                            <p
                                                className="mt-1 text-sm text-danger"
                                                id="new-category-name-error"
                                                role="alert"
                                            >
                                                {categoryForm.errors.name}
                                            </p>
                                        )}
                                    </div>
                                    <div className="min-w-0">
                                        <label className="text-sm font-medium" htmlFor="new-category-parent">
                                            Parent
                                        </label>
                                        <select
                                            aria-describedby={
                                                categoryForm.errors.parent_id ? 'new-category-parent-error' : undefined
                                            }
                                            aria-invalid={Boolean(categoryForm.errors.parent_id)}
                                            className="form-control mt-1.5 min-h-11"
                                            id="new-category-parent"
                                            onChange={(event) => {
                                                categoryForm.setData(
                                                    'parent_id',
                                                    event.target.value ? Number(event.target.value) : null,
                                                );
                                                categoryForm.clearErrors('parent_id');
                                            }}
                                            value={categoryForm.data.parent_id ?? ''}
                                        >
                                            <option value="">No parent</option>
                                            {orderedCategories.map((category) => (
                                                <option key={category.id} value={category.id}>
                                                    {category.path}
                                                </option>
                                            ))}
                                        </select>
                                        {categoryForm.errors.parent_id && (
                                            <p
                                                className="mt-1 text-sm text-danger"
                                                id="new-category-parent-error"
                                                role="alert"
                                            >
                                                {categoryForm.errors.parent_id}
                                            </p>
                                        )}
                                    </div>
                                    {categoryRequestError && (
                                        <p className="text-sm text-danger sm:col-span-2" role="alert">
                                            {categoryRequestError}
                                        </p>
                                    )}
                                    <button
                                        className="inline-flex min-h-11 w-full items-center justify-center rounded-lg bg-success px-4 py-2.5 text-sm font-semibold text-white hover:bg-[#1c4b33] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-success disabled:cursor-wait disabled:opacity-60 lg:col-span-2 lg:w-fit"
                                        disabled={categoryForm.processing}
                                        type="submit"
                                    >
                                        {categoryForm.processing ? 'Adding…' : 'Add category'}
                                    </button>
                                </form>

                                <div className="mt-5">
                                    {categories.length === 0 ? (
                                        <p className="rounded-xl bg-neutral-soft px-4 py-5 text-sm leading-6 text-muted">
                                            Create the first category to start organizing references. The form above is
                                            ready when you are.
                                        </p>
                                    ) : (
                                        <ul className="divide-y divide-line" aria-label="Category list">
                                            {orderedCategories.map((category) => (
                                                <li
                                                    className="min-w-0 py-3"
                                                    key={category.id}
                                                    style={{
                                                        paddingInlineStart: `${Math.min(category.path.split(' / ').length - 1, 4) * 10}px`,
                                                    }}
                                                >
                                                    <CategoryRow category={category} categories={categories} />
                                                </li>
                                            ))}
                                        </ul>
                                    )}
                                </div>
                            </section>

                            <section
                                className="min-w-0 rounded-2xl border border-line bg-surface p-5 sm:p-7"
                                aria-labelledby="tags-title"
                            >
                                <div className="flex min-w-0 items-start justify-between gap-4">
                                    <div className="min-w-0">
                                        <h2 id="tags-title" className="text-xl font-semibold">
                                            Tags
                                        </h2>
                                        <p className="mt-1 text-sm leading-6 text-muted">
                                            Tags work across any category path.
                                        </p>
                                    </div>
                                    <span
                                        aria-label={`${tags.length} tags`}
                                        className="shrink-0 rounded-full bg-info-soft px-3 py-1 text-xs font-semibold text-info"
                                    >
                                        {tags.length}
                                    </span>
                                </div>
                                <form
                                    className="mt-5 grid min-w-0 gap-3 rounded-xl border border-line bg-neutral-soft p-4 sm:grid-cols-[minmax(0,1fr)_auto] sm:items-end"
                                    onSubmit={createTag}
                                >
                                    <div className="min-w-0">
                                        <label className="text-sm font-medium" htmlFor="new-tag-name">
                                            New tag <span className="text-danger">Required</span>
                                        </label>
                                        <input
                                            aria-describedby={tagForm.errors.name ? 'new-tag-name-error' : undefined}
                                            aria-invalid={Boolean(tagForm.errors.name)}
                                            className="form-control mt-1.5 min-h-11"
                                            id="new-tag-name"
                                            maxLength={80}
                                            onChange={(event) => {
                                                tagForm.setData('name', event.target.value);
                                                tagForm.clearErrors('name');
                                            }}
                                            required
                                            value={tagForm.data.name}
                                        />
                                        {tagForm.errors.name && (
                                            <p
                                                className="mt-1 text-sm text-danger"
                                                id="new-tag-name-error"
                                                role="alert"
                                            >
                                                {tagForm.errors.name}
                                            </p>
                                        )}
                                    </div>
                                    <button
                                        className="inline-flex min-h-11 w-full items-center justify-center rounded-lg bg-success px-4 py-2.5 text-sm font-semibold text-white hover:bg-[#1c4b33] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-success disabled:cursor-wait disabled:opacity-60 sm:w-fit"
                                        disabled={tagForm.processing}
                                        type="submit"
                                    >
                                        {tagForm.processing ? 'Adding…' : 'Add tag'}
                                    </button>
                                    {tagRequestError && (
                                        <p className="text-sm text-danger sm:col-span-2" role="alert">
                                            {tagRequestError}
                                        </p>
                                    )}
                                </form>
                                <div className="mt-5">
                                    {tags.length === 0 ? (
                                        <p className="rounded-xl bg-neutral-soft px-4 py-5 text-sm leading-6 text-muted">
                                            Create tags to describe visual styles, components, or ideas. The form above
                                            remains available.
                                        </p>
                                    ) : (
                                        <ul className="divide-y divide-line" aria-label="Tag list">
                                            {[...tags]
                                                .sort((a, b) => a.name.localeCompare(b.name))
                                                .map((tag) => (
                                                    <li className="min-w-0" key={tag.id}>
                                                        <TagRow tag={tag} />
                                                    </li>
                                                ))}
                                        </ul>
                                    )}
                                </div>
                            </section>
                        </div>
                    </div>
                </main>
            </AdminShell>
        </>
    );
}

function CategoryRow({ category, categories }: { category: Category; categories: Category[] }) {
    const form = useForm(`taxonomy/categories/${category.id}`, {
        name: category.name,
        parent_id: category.parent_id,
    });
    const deleteTrigger = useRef<HTMLButtonElement>(null);
    const [deleteOpen, setDeleteOpen] = useState(false);
    const [deleting, setDeleting] = useState(false);
    const [deleteError, setDeleteError] = useState('');
    const [saveError, setSaveError] = useState('');
    const childCount = categories.filter((candidate) => candidate.parent_id === category.id).length;
    const blockedParents = descendantIds(category.id, categories);
    const nameId = `category-${category.id}-name`;
    const parentId = `category-${category.id}-parent`;

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        setSaveError('');
        form.put(`/admin/categories/${category.id}`, {
            onError: (errors) => {
                const targetId = errors.name ? nameId : errors.parent_id ? parentId : undefined;
                if (targetId) window.requestAnimationFrame(() => document.getElementById(targetId)?.focus());
            },
            onHttpException: () => setSaveError('The category could not be saved. Try again.'),
        });
    }

    function remove() {
        setDeleting(true);
        setDeleteError('');
        router.delete(`/admin/categories/${category.id}`, {
            onSuccess: () => setDeleteOpen(false),
            onError: () => setDeleteError('The category could not be deleted. Try again.'),
            onHttpException: () =>
                setDeleteError('The category could not be deleted. Try again when the service is available.'),
            onFinish: () => setDeleting(false),
        });
    }

    return (
        <>
            <form className="grid min-w-0 gap-3" onSubmit={submit}>
                <p className="break-words text-xs font-medium text-muted">{category.path}</p>
                <div className="grid min-w-0 gap-3 lg:grid-cols-2">
                    <div className="min-w-0">
                        <label className="text-xs font-medium text-muted" htmlFor={nameId}>
                            Name <span className="text-danger">Required</span>
                        </label>
                        <input
                            aria-describedby={form.errors.name ? `${nameId}-error` : undefined}
                            aria-invalid={Boolean(form.errors.name)}
                            className="form-control mt-1.5 min-h-11 text-sm"
                            id={nameId}
                            maxLength={120}
                            onChange={(event) => {
                                form.setData('name', event.target.value);
                                form.clearErrors('name');
                            }}
                            required
                            value={form.data.name}
                        />
                        {form.errors.name && (
                            <p className="mt-1 text-sm text-danger" id={`${nameId}-error`} role="alert">
                                {form.errors.name}
                            </p>
                        )}
                    </div>
                    <div className="min-w-0">
                        <label className="text-xs font-medium text-muted" htmlFor={parentId}>
                            Parent
                        </label>
                        <select
                            aria-describedby={form.errors.parent_id ? `${parentId}-error` : undefined}
                            aria-invalid={Boolean(form.errors.parent_id)}
                            className="form-control mt-1.5 min-h-11 text-sm"
                            id={parentId}
                            onChange={(event) => {
                                form.setData('parent_id', event.target.value ? Number(event.target.value) : null);
                                form.clearErrors('parent_id');
                            }}
                            value={form.data.parent_id ?? ''}
                        >
                            <option value="">No parent</option>
                            {[...categories]
                                .filter(
                                    (candidate) => candidate.id !== category.id && !blockedParents.has(candidate.id),
                                )
                                .sort((a, b) => a.path.localeCompare(b.path))
                                .map((candidate) => (
                                    <option key={candidate.id} value={candidate.id}>
                                        {candidate.path}
                                    </option>
                                ))}
                        </select>
                        {form.errors.parent_id && (
                            <p className="mt-1 text-sm text-danger" id={`${parentId}-error`} role="alert">
                                {form.errors.parent_id}
                            </p>
                        )}
                    </div>
                </div>
                {saveError && (
                    <p className="text-sm text-danger" role="alert">
                        {saveError}
                    </p>
                )}
                <div className="flex min-w-0 flex-wrap items-center gap-2">
                    <button
                        className="inline-flex min-h-11 items-center rounded-lg bg-success px-3 py-2 text-sm font-semibold text-white hover:bg-[#1c4b33] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-success disabled:cursor-wait disabled:opacity-60"
                        disabled={form.processing || !form.isDirty}
                        type="submit"
                    >
                        {form.processing ? 'Saving…' : 'Save category'}
                    </button>
                    <button
                        className="inline-flex min-h-11 items-center rounded-lg border border-danger/45 bg-danger-soft px-3 py-2 text-sm font-semibold text-danger hover:bg-[#fbe6e4] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-danger disabled:cursor-not-allowed disabled:opacity-60"
                        disabled={childCount > 0}
                        onClick={() => {
                            setDeleteError('');
                            setDeleteOpen(true);
                        }}
                        ref={deleteTrigger}
                        title={childCount ? 'Move or delete child categories first' : undefined}
                        type="button"
                    >
                        Delete category
                    </button>
                    <span className="text-xs text-muted">
                        {childCount > 0
                            ? `Move or delete ${childCount} child ${childCount === 1 ? 'category' : 'categories'} first.`
                            : `${category.reference_count} linked ${category.reference_count === 1 ? 'reference' : 'references'}.`}
                    </span>
                </div>
            </form>
            <ConfirmActionDialog
                busy={deleting}
                busyLabel="Deleting…"
                confirmLabel="Delete category"
                description={
                    category.reference_count > 0
                        ? `Deleting “${category.path}” will unlink it from ${category.reference_count} ${category.reference_count === 1 ? 'reference' : 'references'}. The references and their images will remain.`
                        : `Delete “${category.path}”? No references currently use this category. Child categories must be moved or deleted first.`
                }
                error={deleteError}
                onConfirm={remove}
                onOpenChange={setDeleteOpen}
                open={deleteOpen}
                title="Delete category?"
                triggerRef={deleteTrigger}
            />
        </>
    );
}

function TagRow({ tag }: { tag: Tag }) {
    const form = useForm(`taxonomy/tags/${tag.id}`, { name: tag.name });
    const deleteTrigger = useRef<HTMLButtonElement>(null);
    const [deleteOpen, setDeleteOpen] = useState(false);
    const [deleting, setDeleting] = useState(false);
    const [deleteError, setDeleteError] = useState('');
    const [saveError, setSaveError] = useState('');
    const nameId = `tag-${tag.id}-name`;

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        setSaveError('');
        form.put(`/admin/tags/${tag.id}`, {
            onError: () => window.requestAnimationFrame(() => document.getElementById(nameId)?.focus()),
            onHttpException: () => setSaveError('The tag could not be saved. Try again.'),
        });
    }

    function remove() {
        setDeleting(true);
        setDeleteError('');
        router.delete(`/admin/tags/${tag.id}`, {
            onSuccess: () => setDeleteOpen(false),
            onError: () => setDeleteError('The tag could not be deleted. Try again.'),
            onHttpException: () =>
                setDeleteError('The tag could not be deleted. Try again when the service is available.'),
            onFinish: () => setDeleting(false),
        });
    }

    return (
        <>
            <form className="grid min-w-0 gap-3 py-4 sm:grid-cols-[minmax(0,1fr)_auto] sm:items-end" onSubmit={submit}>
                <div className="min-w-0">
                    <label className="text-xs font-medium text-muted" htmlFor={nameId}>
                        Name <span className="text-danger">Required</span>
                    </label>
                    <input
                        aria-describedby={form.errors.name ? `${nameId}-error` : undefined}
                        aria-invalid={Boolean(form.errors.name)}
                        className="form-control mt-1.5 min-h-11 text-sm"
                        id={nameId}
                        maxLength={80}
                        onChange={(event) => {
                            form.setData('name', event.target.value);
                            form.clearErrors('name');
                        }}
                        required
                        value={form.data.name}
                    />
                    {form.errors.name && (
                        <p className="mt-1 text-sm text-danger" id={`${nameId}-error`} role="alert">
                            {form.errors.name}
                        </p>
                    )}
                    {saveError && (
                        <p className="mt-1 text-sm text-danger" role="alert">
                            {saveError}
                        </p>
                    )}
                </div>
                <div className="flex flex-wrap gap-2">
                    <button
                        className="inline-flex min-h-11 flex-1 items-center justify-center rounded-lg bg-success px-3 py-2 text-sm font-semibold text-white hover:bg-[#1c4b33] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-success disabled:cursor-wait disabled:opacity-60 sm:flex-none"
                        disabled={form.processing || !form.isDirty}
                        type="submit"
                    >
                        {form.processing ? 'Saving…' : 'Save tag'}
                    </button>
                    <button
                        className="inline-flex min-h-11 flex-1 items-center justify-center rounded-lg border border-danger/45 bg-danger-soft px-3 py-2 text-sm font-semibold text-danger hover:bg-[#fbe6e4] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-danger sm:flex-none"
                        onClick={() => {
                            setDeleteError('');
                            setDeleteOpen(true);
                        }}
                        ref={deleteTrigger}
                        type="button"
                    >
                        Delete tag
                    </button>
                    <span className="flex basis-full items-center text-xs text-muted">
                        {tag.reference_count} linked {tag.reference_count === 1 ? 'reference' : 'references'}
                    </span>
                </div>
            </form>
            <ConfirmActionDialog
                busy={deleting}
                busyLabel="Deleting…"
                confirmLabel="Delete tag"
                description={
                    tag.reference_count > 0
                        ? `Deleting “${tag.name}” will remove this tag from ${tag.reference_count} ${tag.reference_count === 1 ? 'reference' : 'references'}. The references and their images will remain.`
                        : `Delete “${tag.name}”? No references currently use this tag.`
                }
                error={deleteError}
                onConfirm={remove}
                onOpenChange={setDeleteOpen}
                open={deleteOpen}
                title="Delete tag?"
                triggerRef={deleteTrigger}
            />
        </>
    );
}

function descendantIds(categoryId: number, categories: Category[]) {
    const descendants = new Set<number>();
    let hasNewDescendant = true;
    while (hasNewDescendant) {
        hasNewDescendant = false;
        for (const category of categories) {
            if (
                category.parent_id === categoryId ||
                (category.parent_id !== null && descendants.has(category.parent_id))
            ) {
                if (!descendants.has(category.id)) {
                    descendants.add(category.id);
                    hasNewDescendant = true;
                }
            }
        }
    }
    return descendants;
}
