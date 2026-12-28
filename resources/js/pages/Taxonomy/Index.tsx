import { Head, Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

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

interface Props {
    categories: Category[];
    tags: Tag[];
}

export default function TaxonomyIndex({ categories, tags }: Props) {
    const categoryForm = useForm({ name: '', parent_id: null as number | null });
    const tagForm = useForm({ name: '' });

    function createCategory(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        categoryForm.post('/admin/categories');
    }

    function createTag(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        tagForm.post('/admin/tags');
    }

    return (
        <>
            <Head title="Categories and tags" />
            <main className="min-h-screen bg-paper px-5 py-8 text-ink sm:px-8 lg:px-12 lg:py-10">
                <div className="mx-auto max-w-6xl">
                    <header>
                        <Link
                            className="text-sm text-muted underline decoration-line underline-offset-4 hover:text-ink"
                            href="/admin"
                        >
                            ← Back to library
                        </Link>
                        <p className="mt-7 text-xs font-semibold tracking-[0.18em] text-muted">LIBRARY ORGANIZATION</p>
                        <h1 className="mt-2 font-serif text-4xl tracking-[-0.045em] sm:text-5xl">
                            Categories and tags
                        </h1>
                        <p className="mt-4 max-w-2xl text-sm leading-6 text-muted">
                            Build any category tree you need. References can connect to several categories and tags.
                        </p>
                    </header>

                    <div className="mt-9 grid gap-8 xl:grid-cols-2">
                        <section
                            className="rounded-2xl border border-line bg-surface p-5 sm:p-7"
                            aria-labelledby="categories-title"
                        >
                            <div className="flex items-start justify-between gap-4">
                                <div>
                                    <h2 id="categories-title" className="text-xl font-semibold">
                                        Categories
                                    </h2>
                                    <p className="mt-1 text-sm text-muted">Parent categories create nested paths.</p>
                                </div>
                                <span className="rounded-full bg-[#eeede8] px-3 py-1 text-xs text-muted">
                                    {categories.length}
                                </span>
                            </div>

                            <form
                                className="mt-6 grid gap-3 rounded-xl border border-line bg-[#f7f6f2] p-4 sm:grid-cols-[1fr_1fr_auto] sm:items-end"
                                onSubmit={createCategory}
                            >
                                <label className="text-sm font-medium">
                                    New category
                                    <input
                                        className="form-control mt-2"
                                        maxLength={120}
                                        onChange={(event) => categoryForm.setData('name', event.target.value)}
                                        value={categoryForm.data.name}
                                    />
                                    {categoryForm.errors.name && (
                                        <span className="mt-1 block text-xs text-red-700">
                                            {categoryForm.errors.name}
                                        </span>
                                    )}
                                </label>
                                <label className="text-sm font-medium">
                                    Parent
                                    <select
                                        className="form-control mt-2"
                                        onChange={(event) =>
                                            categoryForm.setData(
                                                'parent_id',
                                                event.target.value ? Number(event.target.value) : null,
                                            )
                                        }
                                        value={categoryForm.data.parent_id ?? ''}
                                    >
                                        <option value="">No parent</option>
                                        {categories.map((category) => (
                                            <option key={category.id} value={category.id}>
                                                {category.path}
                                            </option>
                                        ))}
                                    </select>
                                </label>
                                <button
                                    className="rounded-lg bg-ink px-4 py-2.5 text-sm font-medium text-white disabled:opacity-60"
                                    disabled={categoryForm.processing}
                                    type="submit"
                                >
                                    Add
                                </button>
                                {categoryForm.errors.parent_id && (
                                    <p className="text-xs text-red-700 sm:col-span-3">
                                        {categoryForm.errors.parent_id}
                                    </p>
                                )}
                            </form>

                            <div className="mt-5 divide-y divide-line">
                                {categories.length === 0 ? (
                                    <p className="py-5 text-sm text-muted">
                                        Create the first category to start organizing references.
                                    </p>
                                ) : (
                                    categories.map((category) => (
                                        <CategoryRow category={category} categories={categories} key={category.id} />
                                    ))
                                )}
                            </div>
                        </section>

                        <section
                            className="rounded-2xl border border-line bg-surface p-5 sm:p-7"
                            aria-labelledby="tags-title"
                        >
                            <div className="flex items-start justify-between gap-4">
                                <div>
                                    <h2 id="tags-title" className="text-xl font-semibold">
                                        Tags
                                    </h2>
                                    <p className="mt-1 text-sm text-muted">Tags work across any category path.</p>
                                </div>
                                <span className="rounded-full bg-[#eeede8] px-3 py-1 text-xs text-muted">
                                    {tags.length}
                                </span>
                            </div>
                            <form
                                className="mt-6 flex items-end gap-3 rounded-xl border border-line bg-[#f7f6f2] p-4"
                                onSubmit={createTag}
                            >
                                <label className="min-w-0 flex-1 text-sm font-medium">
                                    New tag
                                    <input
                                        className="form-control mt-2"
                                        maxLength={80}
                                        onChange={(event) => tagForm.setData('name', event.target.value)}
                                        value={tagForm.data.name}
                                    />
                                    {tagForm.errors.name && (
                                        <span className="mt-1 block text-xs text-red-700">{tagForm.errors.name}</span>
                                    )}
                                </label>
                                <button
                                    className="rounded-lg bg-ink px-4 py-2.5 text-sm font-medium text-white disabled:opacity-60"
                                    disabled={tagForm.processing}
                                    type="submit"
                                >
                                    Add
                                </button>
                            </form>
                            <div className="mt-5 divide-y divide-line">
                                {tags.length === 0 ? (
                                    <p className="py-5 text-sm text-muted">
                                        Create tags to describe visual styles, components, or ideas.
                                    </p>
                                ) : (
                                    tags.map((tag) => <TagRow key={tag.id} tag={tag} />)
                                )}
                            </div>
                        </section>
                    </div>
                </div>
            </main>
        </>
    );
}

function CategoryRow({ category, categories }: { category: Category; categories: Category[] }) {
    const form = useForm({ name: category.name, parent_id: category.parent_id });
    const hasChildren = categories.some((candidate) => candidate.parent_id === category.id);

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.put(`/admin/categories/${category.id}`);
    }

    function remove() {
        if (hasChildren) return;
        if (window.confirm(`Delete category “${category.path}”? References will be unlinked from it.`)) {
            router.delete(`/admin/categories/${category.id}`);
        }
    }

    return (
        <form className="grid gap-3 py-4 sm:grid-cols-[1fr_1fr_auto] sm:items-end" onSubmit={submit}>
            <label className="text-xs font-medium text-muted">
                Name
                <input
                    className="form-control mt-1.5 text-sm"
                    maxLength={120}
                    onChange={(event) => form.setData('name', event.target.value)}
                    value={form.data.name}
                />
                {form.errors.name && <span className="mt-1 block text-xs text-red-700">{form.errors.name}</span>}
            </label>
            <label className="text-xs font-medium text-muted">
                Parent
                <select
                    className="form-control mt-1.5 text-sm"
                    onChange={(event) =>
                        form.setData('parent_id', event.target.value ? Number(event.target.value) : null)
                    }
                    value={form.data.parent_id ?? ''}
                >
                    <option value="">No parent</option>
                    {categories
                        .filter((candidate) => candidate.id !== category.id)
                        .map((candidate) => (
                            <option key={candidate.id} value={candidate.id}>
                                {candidate.path}
                            </option>
                        ))}
                </select>
                {form.errors.parent_id && (
                    <span className="mt-1 block text-xs text-red-700">{form.errors.parent_id}</span>
                )}
            </label>
            <div className="flex gap-2">
                <button
                    className="rounded-lg border border-line px-3 py-2 text-xs font-medium hover:bg-[#f7f6f2]"
                    disabled={form.processing}
                    type="submit"
                >
                    Save
                </button>
                <button
                    className="rounded-lg border border-line px-3 py-2 text-xs font-medium text-muted hover:text-red-700 disabled:cursor-not-allowed disabled:opacity-50"
                    disabled={hasChildren}
                    onClick={remove}
                    title={hasChildren ? 'Move or delete child categories first' : undefined}
                    type="button"
                >
                    Delete
                </button>
            </div>
        </form>
    );
}

function TagRow({ tag }: { tag: Tag }) {
    const form = useForm({ name: tag.name });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.put(`/admin/tags/${tag.id}`);
    }

    function remove() {
        if (window.confirm(`Delete tag “${tag.name}”? References will be unlinked from it.`)) {
            router.delete(`/admin/tags/${tag.id}`);
        }
    }

    return (
        <form className="grid gap-3 py-4 sm:grid-cols-[1fr_auto] sm:items-end" onSubmit={submit}>
            <label className="text-xs font-medium text-muted">
                Name
                <input
                    className="form-control mt-1.5 text-sm"
                    maxLength={80}
                    onChange={(event) => form.setData('name', event.target.value)}
                    value={form.data.name}
                />
                {form.errors.name && <span className="mt-1 block text-xs text-red-700">{form.errors.name}</span>}
            </label>
            <div className="flex gap-2">
                <button
                    className="rounded-lg border border-line px-3 py-2 text-xs font-medium hover:bg-[#f7f6f2]"
                    disabled={form.processing}
                    type="submit"
                >
                    Save
                </button>
                <button
                    className="rounded-lg border border-line px-3 py-2 text-xs font-medium text-muted hover:text-red-700"
                    onClick={remove}
                    type="button"
                >
                    Delete
                </button>
            </div>
        </form>
    );
}
