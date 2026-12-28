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

    return (
        <>
            <Head title="Reference library" />
            <AdminShell current="library" user={user}>
                <main className="min-w-0 px-5 py-8 sm:px-8 lg:px-12 lg:py-10">
                    <section className="mx-auto max-w-6xl" aria-labelledby="page-title">
                        <header className="flex flex-wrap items-end justify-between gap-5">
                            <div className="max-w-3xl">
                                <p className="text-sm font-medium text-muted">A catalogue for ideas worth keeping</p>
                                <h1
                                    id="page-title"
                                    className="mt-2 font-serif text-4xl leading-[1.04] tracking-[-0.045em] sm:text-5xl"
                                >
                                    Reference library
                                </h1>
                                <p className="mt-4 max-w-2xl text-base leading-7 text-muted">
                                    Search screenshots by their descriptions, notes, sources, and organization.
                                </p>
                            </div>
                            <Link
                                className="inline-flex min-h-11 items-center rounded-xl bg-ink px-5 py-3 text-sm font-medium text-white hover:bg-[#343630] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                href="/admin/references/create"
                            >
                                Add a reference
                            </Link>
                        </header>

                        <form
                            className="mt-7 rounded-2xl border border-line bg-surface p-4 sm:p-5"
                            onSubmit={applyFilters}
                            role="search"
                        >
                            <div className="grid min-w-0 gap-4 lg:grid-cols-[minmax(15rem,1.5fr)_minmax(0,1fr)_minmax(0,1fr)_auto] lg:items-end">
                                <div className="min-w-0">
                                    <label className="mb-1.5 block text-sm font-medium" htmlFor="library-search">
                                        Search references
                                    </label>
                                    <p className="mb-2 text-xs leading-5 text-muted" id="library-search-hint">
                                        Search titles, descriptions, notes, sources, and tags.
                                    </p>
                                    <div className="flex min-w-0 flex-wrap gap-2">
                                        <input
                                            aria-describedby="library-search-hint"
                                            className="form-control min-h-11 min-w-0 flex-1"
                                            id="library-search"
                                            maxLength={200}
                                            onChange={(event) => setQuery(event.target.value)}
                                            placeholder="Try ‘editorial landing page’"
                                            type="search"
                                            value={query}
                                        />
                                        {query && (
                                            <button
                                                className="min-h-11 rounded-lg border border-line px-3 text-sm font-medium hover:bg-[#f7f6f2] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                                onClick={() => {
                                                    setQuery('');
                                                    visit({ q: '', categoryIds, tagIds, sort });
                                                }}
                                                type="button"
                                            >
                                                Clear search
                                            </button>
                                        )}
                                    </div>
                                </div>

                                <details className="min-w-0 rounded-lg border border-line bg-surface p-3">
                                    <summary className="min-h-6 cursor-pointer text-sm font-medium focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink">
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
                                                    className="flex min-h-11 items-start gap-2 rounded-md px-2 py-2 text-sm leading-5 hover:bg-[#f7f6f2]"
                                                    key={category.id}
                                                >
                                                    <input
                                                        checked={categoryIds.includes(category.id)}
                                                        className="mt-1 accent-[#373a34]"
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
                                    <summary className="min-h-6 cursor-pointer text-sm font-medium focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink">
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
                                                    className="flex min-h-11 items-start gap-2 rounded-md px-2 py-2 text-sm leading-5 hover:bg-[#f7f6f2]"
                                                    key={tag.id}
                                                >
                                                    <input
                                                        checked={tagIds.includes(tag.id)}
                                                        className="mt-1 accent-[#373a34]"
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

                                <label className="min-w-0 text-sm font-medium">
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
                            <div className="mt-4 flex flex-wrap items-center justify-between gap-3 border-t border-line pt-4">
                                <div className="flex min-w-0 flex-wrap gap-2" aria-label="Active filters">
                                    {filters.q && (
                                        <button
                                            aria-label={`Remove search filter ${filters.q}`}
                                            className="inline-flex min-h-10 max-w-full items-center gap-2 rounded-full border border-line bg-[#f7f6f2] px-3 py-1 text-left text-xs font-medium break-words hover:bg-[#eeede8] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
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
                                            Search: {filters.q} <span aria-hidden="true">×</span>
                                        </button>
                                    )}
                                    {selectedCategories.map((category) => (
                                        <button
                                            aria-label={`Remove category filter ${category.path ?? category.name}`}
                                            className="inline-flex min-h-10 max-w-full items-center gap-2 rounded-full border border-line bg-[#f7f6f2] px-3 py-1 text-left text-xs font-medium break-words hover:bg-[#eeede8] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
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
                                            {category.path ?? category.name} <span aria-hidden="true">×</span>
                                        </button>
                                    ))}
                                    {selectedTags.map((tag) => (
                                        <button
                                            aria-label={`Remove tag filter ${tag.name}`}
                                            className="inline-flex min-h-10 max-w-full items-center gap-2 rounded-full border border-line bg-[#f7f6f2] px-3 py-1 text-left text-xs font-medium break-words hover:bg-[#eeede8] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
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
                                            {tag.name} <span aria-hidden="true">×</span>
                                        </button>
                                    ))}
                                </div>
                                <div className="flex w-full flex-wrap gap-2 sm:w-auto">
                                    {isFiltered && (
                                        <button
                                            className="inline-flex min-h-11 flex-1 items-center justify-center rounded-lg border border-line px-4 py-2 text-sm font-medium hover:bg-[#f7f6f2] sm:flex-none"
                                            onClick={clearAll}
                                            type="button"
                                        >
                                            Clear search and filters
                                        </button>
                                    )}
                                    <button
                                        className="inline-flex min-h-11 flex-1 items-center justify-center rounded-lg bg-ink px-4 py-2 text-sm font-semibold text-white hover:bg-[#343630] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink disabled:cursor-wait disabled:opacity-60 sm:flex-none"
                                        disabled={loading}
                                        type="submit"
                                    >
                                        {loading ? 'Loading…' : 'Apply filters'}
                                    </button>
                                </div>
                            </div>
                        </form>

                        <section className="mt-8" aria-labelledby="results-title">
                            <div className="flex flex-wrap items-end justify-between gap-3">
                                <div>
                                    <h2
                                        className="rounded-sm text-xl font-semibold tracking-tight focus:outline-none focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-ink"
                                        id="results-title"
                                        ref={resultsHeading}
                                        tabIndex={-1}
                                    >
                                        {isFiltered ? 'Search results' : 'Latest references'}
                                    </h2>
                                    <p className="mt-1 text-sm text-muted" role="status" aria-live="polite">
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
                                    className="mt-4 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-red-300 bg-red-50 px-4 py-3 text-sm text-red-900"
                                    role="alert"
                                >
                                    <span>{loadError}</span>
                                    <button
                                        className="min-h-11 rounded-lg border border-red-400 px-3 font-semibold hover:bg-red-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-800"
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
                                        className="rounded-[1.75rem] border border-dashed border-[#aaa99f] bg-[#f7f6f2] px-5 py-10 text-center sm:px-12 sm:py-12"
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
                                                    className="inline-flex min-h-11 items-center rounded-lg border border-line bg-surface px-4 py-2 text-sm font-medium hover:bg-[#eeede8] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                                    onClick={clearAll}
                                                    type="button"
                                                >
                                                    Clear search and filters
                                                </button>
                                            )}
                                            <Link
                                                className="inline-flex min-h-11 items-center rounded-lg bg-ink px-4 py-2 text-sm font-semibold text-white hover:bg-[#343630] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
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
                                                className="reference-card group min-w-0 overflow-hidden rounded-2xl border border-line bg-surface transition hover:-translate-y-0.5 hover:shadow-md focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink motion-reduce:transition-none motion-reduce:hover:transform-none"
                                                href={`/admin/references/${reference.id}`}
                                                key={reference.id}
                                                onSuccess={focusResults}
                                            >
                                                <div className="aspect-[4/3] overflow-hidden bg-[#e6e5df]">
                                                    <img
                                                        alt=""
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
