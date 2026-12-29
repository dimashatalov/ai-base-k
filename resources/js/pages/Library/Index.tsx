import { Dialog } from '@base-ui/react/dialog';
import { Head, Link, router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { AdminShell } from '../../components/AdminShell';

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
    filters: {
        q: string;
        category_ids: number[];
        tag_ids: number[];
        sort: 'recent' | 'title';
    };
    categories: Choice[];
    tags: Choice[];
}

interface FilterRequest {
    q: string;
    categoryIds: number[];
    tagIds: number[];
    sort: 'recent' | 'title';
}

const PAGE_SIZE = 24;

function displayPaginationLabel(label: string) {
    return label.replaceAll('&laquo;', '←').replaceAll('&raquo;', '→');
}

function paginationAccessibleLabel(label: string) {
    const text = displayPaginationLabel(label)
        .replace(/<[^>]*>/g, '')
        .trim();
    if (/previous/i.test(text)) return 'Previous page';
    if (/next/i.test(text)) return 'Next page';
    return `Page ${text}`;
}

export default function LibraryIndex({ categories, filters, references, tags, user }: Props) {
    const [query, setQuery] = useState(filters.q);
    const [categoryIds, setCategoryIds] = useState(filters.category_ids);
    const [tagIds, setTagIds] = useState(filters.tag_ids);
    const [sort, setSort] = useState(filters.sort);
    const [loading, setLoading] = useState(false);
    const [loadError, setLoadError] = useState('');
    const [mobileFiltersOpen, setMobileFiltersOpen] = useState(false);
    const resultsHeading = useRef<HTMLHeadingElement>(null);

    useEffect(() => {
        setQuery(filters.q);
        setCategoryIds(filters.category_ids);
        setTagIds(filters.tag_ids);
        setSort(filters.sort);
    }, [filters]);

    const isFiltered = Boolean(filters.q || filters.category_ids.length || filters.tag_ids.length);
    const firstResult = references.total === 0 ? 0 : (references.current_page - 1) * PAGE_SIZE + 1;
    const lastResult = Math.min(references.current_page * PAGE_SIZE, references.total);

    function focusResults() {
        window.requestAnimationFrame(() => resultsHeading.current?.focus());
    }

    function visit(next: FilterRequest) {
        setLoadError('');
        router.get(
            '/admin',
            {
                q: next.q.trim(),
                category_ids: next.categoryIds.join(','),
                tag_ids: next.tagIds.join(','),
                sort: next.sort,
                page: 1,
            },
            {
                preserveScroll: true,
                preserveState: true,
                onStart: () => setLoading(true),
                onSuccess: () => {
                    setLoadError('');
                    focusResults();
                },
                onError: () => setLoadError('References could not be loaded. Try again.'),
                onHttpException: () => {
                    setLoadError('References could not be loaded. Try again.');
                },
                onFinish: () => setLoading(false),
            },
        );
    }

    function applyFilters(event?: React.FormEvent<HTMLFormElement>) {
        event?.preventDefault();
        visit({ q: query, categoryIds, tagIds, sort });
    }

    function toggleCategory(id: number) {
        setCategoryIds((current) =>
            current.includes(id) ? current.filter((value) => value !== id) : [...current, id].sort((a, b) => a - b),
        );
    }

    function toggleTag(id: number) {
        setTagIds((current) =>
            current.includes(id) ? current.filter((value) => value !== id) : [...current, id].sort((a, b) => a - b),
        );
    }

    function clearAll() {
        setQuery('');
        setCategoryIds([]);
        setTagIds([]);
        setSort('recent');
        visit({ q: '', categoryIds: [], tagIds: [], sort: 'recent' });
    }

    const selectedCategories = categories.filter((category) => filters.category_ids.includes(category.id));
    const selectedTags = tags.filter((tag) => filters.tag_ids.includes(tag.id));
    const selectedFilterCount = filters.category_ids.length + filters.tag_ids.length;

    return (
        <>
            <Head title="Reference library" />
            <AdminShell current="library" user={user}>
                <main className="min-w-0 py-8 lg:py-10">
                    <section className="page-container" aria-labelledby="page-title">
                        <header className="flex flex-col items-start justify-between gap-5 sm:flex-row sm:items-end">
                            <div className="max-w-3xl">
                                <p className="text-sm font-medium text-muted">A catalogue for ideas worth keeping</p>
                                <h1
                                    id="page-title"
                                    className="mt-2 break-words font-sans text-4xl leading-[1.04] tracking-[-0.045em] sm:text-5xl"
                                >
                                    Reference library
                                </h1>
                                <p className="mt-4 max-w-2xl text-base leading-7 text-muted">
                                    Search screenshots by their descriptions, notes, sources, and organization.
                                </p>
                            </div>
                            <Link
                                className="inline-flex min-h-11 w-full items-center justify-center rounded-xl bg-success px-5 py-3 text-sm font-semibold text-white hover:bg-[#1c4b33] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-success sm:w-auto"
                                href="/admin/references/create"
                            >
                                Add a reference
                            </Link>
                        </header>

                        <div className="mt-7">
                            <div className="grid gap-3 md:hidden">
                                <form className="min-w-0" onSubmit={applyFilters} role="search">
                                    <label className="mb-1.5 block text-sm font-medium" htmlFor="library-search-mobile">
                                        Search references
                                    </label>
                                    <p className="mb-2 text-xs leading-5 text-muted" id="library-search-mobile-hint">
                                        Search titles, descriptions, notes, sources, and tags.
                                    </p>
                                    <input
                                        aria-describedby="library-search-mobile-hint"
                                        className="form-control min-h-11"
                                        id="library-search-mobile"
                                        maxLength={200}
                                        onChange={(event) => setQuery(event.target.value)}
                                        placeholder="Try ‘editorial landing page’"
                                        type="search"
                                        value={query}
                                    />
                                    <button
                                        className="mt-3 inline-flex min-h-11 w-full items-center justify-center rounded-lg bg-ink px-4 py-2 text-sm font-semibold text-white hover:bg-[#343630] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink disabled:cursor-wait disabled:opacity-60"
                                        disabled={loading}
                                        type="submit"
                                    >
                                        {loading ? 'Searching…' : 'Search'}
                                    </button>
                                </form>
                                <Dialog.Root open={mobileFiltersOpen} onOpenChange={setMobileFiltersOpen}>
                                    <Dialog.Trigger
                                        className="inline-flex min-h-11 w-full items-center justify-center gap-2 rounded-lg border border-info/35 bg-info-soft px-4 py-2 text-sm font-semibold text-info hover:bg-[#dde9f0] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-info"
                                        type="button"
                                    >
                                        Filters{selectedFilterCount ? ` (${selectedFilterCount} selected)` : ''}
                                    </Dialog.Trigger>
                                    <Dialog.Portal>
                                        <Dialog.Backdrop className="fixed inset-0 z-40 bg-ink/50 transition-opacity duration-150 data-ending-style:opacity-0 data-starting-style:opacity-0" />
                                        <Dialog.Popup className="fixed inset-x-0 bottom-0 z-50 flex max-h-[92dvh] flex-col overflow-hidden rounded-t-2xl border border-line bg-surface text-ink shadow-2xl transition-transform duration-200 data-ending-style:translate-y-full data-starting-style:translate-y-full motion-reduce:transition-none">
                                            <header className="flex items-start justify-between gap-4 border-b border-line px-5 py-4">
                                                <div>
                                                    <Dialog.Title className="text-lg font-semibold">
                                                        Filter references
                                                    </Dialog.Title>
                                                    <Dialog.Description className="mt-1 text-sm text-muted">
                                                        Choose categories, tags, and sort order.
                                                    </Dialog.Description>
                                                </div>
                                                <Dialog.Close
                                                    aria-label="Close filters"
                                                    className="inline-flex min-h-11 min-w-11 items-center justify-center rounded-lg border border-line text-xl leading-none hover:bg-neutral-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                                >
                                                    <span aria-hidden="true">×</span>
                                                </Dialog.Close>
                                            </header>
                                            <form
                                                className="flex min-h-0 flex-1 flex-col"
                                                onSubmit={(event) => {
                                                    applyFilters(event);
                                                    setMobileFiltersOpen(false);
                                                }}
                                            >
                                                <div className="min-h-0 flex-1 space-y-5 overflow-y-auto px-5 py-5">
                                                    <fieldset>
                                                        <legend className="text-sm font-semibold">Categories</legend>
                                                        <div className="mt-2 max-h-48 space-y-1 overflow-y-auto">
                                                            {categories.length ? (
                                                                categories.map((category) => (
                                                                    <label
                                                                        className="flex min-h-11 items-start gap-3 rounded-lg px-2 py-2 text-sm leading-5 hover:bg-neutral-soft"
                                                                        key={category.id}
                                                                    >
                                                                        <input
                                                                            checked={categoryIds.includes(category.id)}
                                                                            className="mt-1 accent-info"
                                                                            onChange={() => toggleCategory(category.id)}
                                                                            type="checkbox"
                                                                        />
                                                                        <span className="break-words">
                                                                            {category.path ?? category.name}
                                                                        </span>
                                                                    </label>
                                                                ))
                                                            ) : (
                                                                <p className="text-sm text-muted">
                                                                    No categories to filter by.
                                                                </p>
                                                            )}
                                                        </div>
                                                    </fieldset>
                                                    <fieldset>
                                                        <legend className="text-sm font-semibold">Tags</legend>
                                                        <div className="mt-2 max-h-48 space-y-1 overflow-y-auto">
                                                            {tags.length ? (
                                                                tags.map((tag) => (
                                                                    <label
                                                                        className="flex min-h-11 items-start gap-3 rounded-lg px-2 py-2 text-sm leading-5 hover:bg-neutral-soft"
                                                                        key={tag.id}
                                                                    >
                                                                        <input
                                                                            checked={tagIds.includes(tag.id)}
                                                                            className="mt-1 accent-info"
                                                                            onChange={() => toggleTag(tag.id)}
                                                                            type="checkbox"
                                                                        />
                                                                        <span className="break-words">{tag.name}</span>
                                                                    </label>
                                                                ))
                                                            ) : (
                                                                <p className="text-sm text-muted">
                                                                    No tags to filter by.
                                                                </p>
                                                            )}
                                                        </div>
                                                    </fieldset>
                                                    <label className="block text-sm font-semibold">
                                                        Sort by
                                                        <select
                                                            className="form-control mt-1.5 min-h-11"
                                                            onChange={(event) =>
                                                                setSort(event.target.value as FilterRequest['sort'])
                                                            }
                                                            value={sort}
                                                        >
                                                            <option value="recent">Recently added</option>
                                                            <option value="title">Title</option>
                                                        </select>
                                                    </label>
                                                </div>
                                                <div className="flex flex-wrap gap-3 border-t border-line bg-surface px-5 py-4">
                                                    {isFiltered && (
                                                        <button
                                                            className="inline-flex min-h-11 flex-1 items-center justify-center rounded-lg border border-line px-4 py-2 text-sm font-medium hover:bg-neutral-soft"
                                                            onClick={() => {
                                                                clearAll();
                                                                setMobileFiltersOpen(false);
                                                            }}
                                                            type="button"
                                                        >
                                                            Clear all
                                                        </button>
                                                    )}
                                                    <button
                                                        className="inline-flex min-h-11 flex-1 items-center justify-center rounded-lg bg-info px-4 py-2 text-sm font-semibold text-white hover:bg-[#1d4968] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-info disabled:cursor-wait disabled:opacity-60"
                                                        disabled={loading}
                                                        type="submit"
                                                    >
                                                        {loading ? 'Loading…' : 'Apply filters'}
                                                    </button>
                                                </div>
                                            </form>
                                        </Dialog.Popup>
                                    </Dialog.Portal>
                                </Dialog.Root>
                            </div>

                            <form
                                className="hidden rounded-2xl border border-line bg-surface p-4 sm:p-5 md:block"
                                onSubmit={applyFilters}
                                role="search"
                            >
                                <div className="grid min-w-0 gap-4 xl:grid-cols-[minmax(15rem,1.5fr)_minmax(0,1fr)_minmax(0,1fr)_minmax(9rem,0.7fr)] xl:items-end">
                                    <div className="min-w-0">
                                        <label className="mb-1.5 block text-sm font-medium" htmlFor="library-search">
                                            Search references
                                        </label>
                                        <p className="mb-2 text-xs leading-5 text-muted" id="library-search-hint">
                                            Search titles, descriptions, notes, sources, and tags.
                                        </p>
                                        <input
                                            aria-describedby="library-search-hint"
                                            className="form-control min-h-11 min-w-0"
                                            id="library-search"
                                            maxLength={200}
                                            onChange={(event) => setQuery(event.target.value)}
                                            placeholder="Try ‘editorial landing page’"
                                            type="search"
                                            value={query}
                                        />
                                    </div>
                                    <details className="min-w-0 rounded-lg border border-line bg-surface p-3">
                                        <summary className="min-h-6 cursor-pointer text-sm font-semibold focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink">
                                            Categories
                                            {filters.category_ids.length
                                                ? ` (${filters.category_ids.length} selected)`
                                                : ''}
                                        </summary>
                                        <fieldset
                                            className="mt-3 max-h-56 space-y-1 overflow-y-auto"
                                            aria-label="Filter by category"
                                        >
                                            <legend className="sr-only">Filter by category</legend>
                                            {categories.length ? (
                                                categories.map((category) => (
                                                    <label
                                                        className="flex min-h-11 items-start gap-2 rounded-md px-2 py-2 text-sm leading-5 hover:bg-neutral-soft"
                                                        key={category.id}
                                                    >
                                                        <input
                                                            checked={categoryIds.includes(category.id)}
                                                            className="mt-1 accent-info"
                                                            onChange={() => toggleCategory(category.id)}
                                                            type="checkbox"
                                                        />
                                                        <span className="break-words">
                                                            {category.path ?? category.name}
                                                        </span>
                                                    </label>
                                                ))
                                            ) : (
                                                <p className="text-sm text-muted">No categories to filter by.</p>
                                            )}
                                        </fieldset>
                                    </details>
                                    <details className="min-w-0 rounded-lg border border-line bg-surface p-3">
                                        <summary className="min-h-6 cursor-pointer text-sm font-semibold focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink">
                                            Tags{filters.tag_ids.length ? ` (${filters.tag_ids.length} selected)` : ''}
                                        </summary>
                                        <fieldset
                                            className="mt-3 max-h-56 space-y-1 overflow-y-auto"
                                            aria-label="Filter by tag"
                                        >
                                            <legend className="sr-only">Filter by tag</legend>
                                            {tags.length ? (
                                                tags.map((tag) => (
                                                    <label
                                                        className="flex min-h-11 items-start gap-2 rounded-md px-2 py-2 text-sm leading-5 hover:bg-neutral-soft"
                                                        key={tag.id}
                                                    >
                                                        <input
                                                            checked={tagIds.includes(tag.id)}
                                                            className="mt-1 accent-info"
                                                            onChange={() => toggleTag(tag.id)}
                                                            type="checkbox"
                                                        />
                                                        <span className="break-words">{tag.name}</span>
                                                    </label>
                                                ))
                                            ) : (
                                                <p className="text-sm text-muted">No tags to filter by.</p>
                                            )}
                                        </fieldset>
                                    </details>
                                    <label className="min-w-0 text-sm font-semibold">
                                        Sort by
                                        <select
                                            className="form-control mt-1.5 min-h-11"
                                            onChange={(event) => setSort(event.target.value as FilterRequest['sort'])}
                                            value={sort}
                                        >
                                            <option value="recent">Recently added</option>
                                            <option value="title">Title</option>
                                        </select>
                                    </label>
                                </div>
                                <div className="mt-4 flex flex-wrap items-center justify-end gap-3 border-t border-line pt-4">
                                    {isFiltered && (
                                        <button
                                            className="inline-flex min-h-11 items-center justify-center rounded-lg border border-line px-4 py-2 text-sm font-medium hover:bg-neutral-soft"
                                            onClick={clearAll}
                                            type="button"
                                        >
                                            Clear search and filters
                                        </button>
                                    )}
                                    <button
                                        className="inline-flex min-h-11 items-center justify-center rounded-lg bg-info px-4 py-2 text-sm font-semibold text-white hover:bg-[#1d4968] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-info disabled:cursor-wait disabled:opacity-60"
                                        disabled={loading}
                                        type="submit"
                                    >
                                        {loading ? 'Loading…' : 'Apply filters'}
                                    </button>
                                </div>
                            </form>

                            {(filters.q || selectedCategories.length > 0 || selectedTags.length > 0) && (
                                <div
                                    className="mt-4 flex flex-wrap items-center gap-2"
                                    aria-label="Active filters"
                                    role="group"
                                >
                                    <span className="mr-1 text-xs font-semibold uppercase tracking-wide text-muted">
                                        Active filters
                                    </span>
                                    {filters.q && (
                                        <button
                                            aria-label={`Remove search filter ${filters.q}`}
                                            className="inline-flex min-h-10 max-w-full items-center gap-2 rounded-full border border-line bg-neutral-soft px-3 py-1 text-left text-xs font-medium break-words hover:bg-[#e3e2dc] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                            onClick={() => {
                                                setQuery('');
                                                visit({
                                                    q: '',
                                                    categoryIds: filters.category_ids,
                                                    tagIds: filters.tag_ids,
                                                    sort,
                                                });
                                            }}
                                            type="button"
                                        >
                                            Search: {filters.q}
                                            <span aria-hidden="true">×</span>
                                        </button>
                                    )}
                                    {selectedCategories.map((category) => (
                                        <button
                                            aria-label={`Remove category filter ${category.path ?? category.name}`}
                                            className="inline-flex min-h-10 max-w-full items-center gap-2 rounded-full border border-line bg-neutral-soft px-3 py-1 text-left text-xs font-medium break-words hover:bg-[#e3e2dc] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                            key={category.id}
                                            onClick={() => {
                                                const next = filters.category_ids.filter((id) => id !== category.id);
                                                setCategoryIds(next);
                                                visit({
                                                    q: filters.q,
                                                    categoryIds: next,
                                                    tagIds: filters.tag_ids,
                                                    sort,
                                                });
                                            }}
                                            type="button"
                                        >
                                            {category.path ?? category.name}
                                            <span aria-hidden="true">×</span>
                                        </button>
                                    ))}
                                    {selectedTags.map((tag) => (
                                        <button
                                            aria-label={`Remove tag filter ${tag.name}`}
                                            className="inline-flex min-h-10 max-w-full items-center gap-2 rounded-full border border-line bg-neutral-soft px-3 py-1 text-left text-xs font-medium break-words hover:bg-[#e3e2dc] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                            key={tag.id}
                                            onClick={() => {
                                                const next = filters.tag_ids.filter((id) => id !== tag.id);
                                                setTagIds(next);
                                                visit({
                                                    q: filters.q,
                                                    categoryIds: filters.category_ids,
                                                    tagIds: next,
                                                    sort,
                                                });
                                            }}
                                            type="button"
                                        >
                                            {tag.name}
                                            <span aria-hidden="true">×</span>
                                        </button>
                                    ))}
                                    <button
                                        className="inline-flex min-h-10 items-center rounded-full px-3 text-xs font-semibold text-info underline underline-offset-2 hover:text-[#1d4968]"
                                        onClick={clearAll}
                                        type="button"
                                    >
                                        Clear all
                                    </button>
                                </div>
                            )}
                        </div>

                        <section className="mt-8" aria-labelledby="results-title">
                            <div className="flex flex-wrap items-end justify-between gap-3">
                                <div>
                                    <h2
                                        className="break-words rounded-sm text-xl font-semibold tracking-tight focus:outline-none focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-ink"
                                        id="results-title"
                                        ref={resultsHeading}
                                        tabIndex={-1}
                                    >
                                        {isFiltered ? 'Search results' : 'Latest references'}
                                    </h2>
                                    <p
                                        className={`mt-1 text-sm ${loading ? 'font-medium text-warning' : 'text-muted'}`}
                                        role="status"
                                        aria-live="polite"
                                    >
                                        {loading
                                            ? 'Loading references'
                                            : references.total === 0
                                              ? '0 references'
                                              : `Showing ${firstResult}–${lastResult} of ${references.total} references`}
                                    </p>
                                </div>
                                <Link
                                    className="inline-flex min-h-11 items-center text-sm font-medium text-muted underline decoration-line underline-offset-4 hover:text-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                    href="/admin/taxonomy"
                                >
                                    Manage categories and tags
                                </Link>
                            </div>

                            {loadError && (
                                <div
                                    className="mt-4 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-danger/30 bg-danger-soft px-4 py-3 text-sm text-danger"
                                    role="alert"
                                >
                                    <span>{loadError}</span>
                                    <button
                                        className="min-h-11 rounded-lg border border-danger/50 px-3 font-semibold hover:bg-[#fbe6e4] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-danger"
                                        onClick={() =>
                                            visit({
                                                q: filters.q,
                                                categoryIds: filters.category_ids,
                                                tagIds: filters.tag_ids,
                                                sort,
                                            })
                                        }
                                        type="button"
                                    >
                                        Retry
                                    </button>
                                </div>
                            )}

                            <div aria-busy={loading} className="mt-5">
                                {loading ? (
                                    <div className="grid gap-5 sm:grid-cols-2 xl:grid-cols-3" aria-hidden="true">
                                        {[0, 1, 2].map((item) => (
                                            <div
                                                className="overflow-hidden rounded-2xl border border-line bg-surface"
                                                key={item}
                                            >
                                                <div className="aspect-[4/3] animate-pulse bg-[#e6e5df] motion-reduce:animate-none" />
                                                <div className="space-y-3 p-5">
                                                    <div className="h-4 w-2/3 animate-pulse rounded bg-[#e6e5df] motion-reduce:animate-none" />
                                                    <div className="h-3 w-full animate-pulse rounded bg-[#e6e5df] motion-reduce:animate-none" />
                                                </div>
                                            </div>
                                        ))}
                                    </div>
                                ) : references.data.length === 0 ? (
                                    <section
                                        className="rounded-2xl border border-dashed border-control-line bg-neutral-soft px-5 py-10 text-center sm:px-12 sm:py-12"
                                        aria-labelledby="empty-title"
                                    >
                                        <h3 className="text-xl font-semibold tracking-tight" id="empty-title">
                                            {isFiltered ? 'No references match' : 'The library is empty for now'}
                                        </h3>
                                        <p className="mx-auto mt-2 max-w-lg text-sm leading-6 text-muted">
                                            {isFiltered
                                                ? 'Try another search or remove one of the active filters.'
                                                : 'Create a reference by selecting an image or pasting one from the clipboard.'}
                                        </p>
                                        <div className="mt-5 flex flex-wrap justify-center gap-3">
                                            {isFiltered && (
                                                <button
                                                    className="inline-flex min-h-11 items-center rounded-lg border border-line bg-surface px-4 py-2 text-sm font-medium hover:bg-neutral-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                                    onClick={clearAll}
                                                    type="button"
                                                >
                                                    Clear search and filters
                                                </button>
                                            )}
                                            <Link
                                                className="inline-flex min-h-11 items-center rounded-lg bg-success px-4 py-2 text-sm font-semibold text-white hover:bg-[#1c4b33] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-success"
                                                href="/admin/references/create"
                                            >
                                                {isFiltered ? 'Add a reference' : 'Add the first reference'}
                                            </Link>
                                        </div>
                                    </section>
                                ) : (
                                    <div className="grid gap-5 sm:grid-cols-2 xl:grid-cols-3">
                                        {references.data.map((reference) => (
                                            <Link
                                                className="reference-card group min-w-0 overflow-hidden rounded-2xl border border-line bg-surface transition hover:-translate-y-0.5 hover:border-[#aaa99f] hover:shadow-md focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink motion-reduce:transition-none motion-reduce:hover:transform-none"
                                                href={`/admin/references/${reference.id}`}
                                                key={reference.id}
                                                onSuccess={focusResults}
                                            >
                                                <div className="aspect-[4/3] overflow-hidden bg-[#e6e5df]">
                                                    <img
                                                        alt={`Listing thumbnail for ${reference.title}`}
                                                        className="h-full w-full object-cover transition duration-300 group-hover:scale-[1.02] motion-reduce:transition-none motion-reduce:group-hover:transform-none"
                                                        loading="lazy"
                                                        src={reference.thumbnail_url}
                                                    />
                                                </div>
                                                <div className="min-w-0 p-5">
                                                    <h3 className="break-words font-semibold tracking-tight">
                                                        {reference.title}
                                                    </h3>
                                                    {reference.description && (
                                                        <p className="mt-2 line-clamp-3 break-words text-sm leading-6 text-muted">
                                                            {reference.description}
                                                        </p>
                                                    )}
                                                    {reference.categories.length > 0 && (
                                                        <p className="mt-4 break-words text-xs text-muted">
                                                            {reference.categories
                                                                .map((category) => category.path ?? category.name)
                                                                .join(' · ')}
                                                        </p>
                                                    )}
                                                    {reference.tags.length > 0 && (
                                                        <div className="mt-3 flex flex-wrap gap-2">
                                                            {reference.tags.map((tag) => (
                                                                <span
                                                                    className="max-w-full break-words rounded-full border border-line px-2.5 py-1 text-[11px] text-muted"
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
                            </div>

                            {references.last_page > 1 && !loading && (
                                <nav
                                    className="mt-8 flex flex-wrap items-center justify-center gap-2"
                                    aria-label="Reference pages"
                                >
                                    {references.links.map((link, index) => {
                                        const label = displayPaginationLabel(link.label)
                                            .replace(/<[^>]*>/g, '')
                                            .trim();
                                        const accessibleLabel = paginationAccessibleLabel(link.label);
                                        return link.url ? (
                                            <Link
                                                aria-current={link.active ? 'page' : undefined}
                                                aria-label={accessibleLabel}
                                                className={`inline-flex min-h-11 items-center justify-center rounded-lg border px-3 py-2 text-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink ${link.active ? 'border-ink bg-ink text-white' : 'border-line bg-surface text-ink hover:bg-[#f7f6f2]'}`}
                                                href={link.url}
                                                key={`${link.label}-${index}`}
                                                onSuccess={focusResults}
                                            >
                                                {label}
                                            </Link>
                                        ) : (
                                            <button
                                                aria-label={`${accessibleLabel}, unavailable`}
                                                className="inline-flex min-h-11 items-center justify-center rounded-lg border border-line bg-[#f7f6f2] px-3 py-2 text-sm text-muted"
                                                disabled
                                                key={`${link.label}-${index}`}
                                                type="button"
                                            >
                                                {label}
                                            </button>
                                        );
                                    })}
                                </nav>
                            )}
                        </section>
                    </section>
                </main>
            </AdminShell>
        </>
    );
}
