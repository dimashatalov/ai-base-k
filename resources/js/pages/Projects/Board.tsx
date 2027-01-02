import { Head, Link, router, useForm, usePage } from '@inertiajs/react';
import { useEffect, useMemo, useRef, useState } from 'react';
import type { FormEvent, ReactNode } from 'react';

import { AdminShell } from '../../components/AdminShell';
import { ConfirmActionDialog } from '../../components/ConfirmActionDialog';

interface Project {
    id: number;
    name: string;
}
interface Column {
    id: number;
    name: string;
    position: number;
    is_builtin: boolean;
}
interface Member {
    id: number;
    user_id: number;
    name: string;
    email: string;
    role: string;
}
interface ContextCard {
    id: number;
    title: string;
    body: string;
    links: string[];
    attachments: ContextAttachment[];
    author: string;
    editor: string;
    created_at: string;
    updated_at: string;
}
interface ContextAttachment {
    id: number;
    original_name: string;
    content_type: string;
    size_bytes: number;
    download_path: string;
    thumbnail_path: string | null;
}
interface Task {
    id: number;
    column_id: number;
    title: string;
    description: string;
    creator: string;
    assignee: string | null;
    editor: string;
    priority: string;
    image_preview_path: string | null;
    created_at: string;
    updated_at: string;
}
interface Props {
    user: string;
    project: Project;
    is_admin: boolean;
    columns: Column[];
    context_cards: ContextCard[];
    tasks: Task[];
    members: Member[];
    filters: { q: string };
}
interface TaskData {
    title: string;
    description: string;
    priority: string;
    assigned_to: string;
}
interface ContextData {
    title: string;
    body: string;
    links: string;
}

export default function ProjectBoard({
    columns,
    context_cards,
    filters,
    is_admin,
    members,
    project,
    tasks,
    user,
}: Props) {
    const status = usePage().props.status;
    const [selectedColumn, setSelectedColumn] = useState(columns[0]?.id ?? 0);
    const [query, setQuery] = useState(filters.q);
    const [contextOpen, setContextOpen] = useState(false);
    const [columnName, setColumnName] = useState('');
    const columnNavigation = useRef<HTMLElement>(null);
    const searchInput = useRef<HTMLInputElement>(null);
    const taskForm = useForm<TaskData>({ title: '', description: '', priority: 'medium', assigned_to: '' });
    const contextForm = useForm<ContextData>({ title: '', body: '', links: '' });
    useEffect(() => setQuery(filters.q), [filters.q]);
    const contexts = useMemo(() => context_cards, [context_cards]);
    const selectedColumnIndex = Math.max(
        0,
        columns.findIndex((column) => column.id === selectedColumn),
    );
    const isSearching = Boolean(filters.q.trim());
    const noMatchingTasks = isSearching && tasks.length === 0;

    function search(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        router.get(
            `/admin/projects/${project.id}`,
            { q: query.trim() },
            { preserveState: true, preserveScroll: true, replace: true },
        );
    }
    function clearSearch() {
        setQuery('');
        searchInput.current?.focus();
        router.get(`/admin/projects/${project.id}`, {}, { preserveState: true, preserveScroll: true, replace: true });
    }
    function createTask(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        taskForm.post(`/admin/projects/${project.id}/tasks`, { onSuccess: () => taskForm.reset() });
    }
    function createContext(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        contextForm.post(`/admin/projects/${project.id}/context`, {
            onSuccess: () => {
                contextForm.reset();
                setContextOpen(false);
            },
        });
    }
    function addColumn(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        router.post(
            `/admin/projects/${project.id}/columns`,
            { name: columnName },
            { onSuccess: () => setColumnName('') },
        );
    }
    function selectAdjacentColumn(direction: -1 | 1) {
        const nextColumn = columns[selectedColumnIndex + direction];
        if (nextColumn) setSelectedColumn(nextColumn.id);
    }
    function keepColumnButtonVisible(button: HTMLButtonElement) {
        const navigation = columnNavigation.current;
        if (!navigation) return;

        const navigationBounds = navigation.getBoundingClientRect();
        const buttonBounds = button.getBoundingClientRect();
        if (buttonBounds.left < navigationBounds.left) {
            navigation.scrollTo({ left: navigation.scrollLeft - (navigationBounds.left - buttonBounds.left) - 8 });
        } else if (buttonBounds.right > navigationBounds.right) {
            navigation.scrollTo({ left: navigation.scrollLeft + buttonBounds.right - navigationBounds.right + 8 });
        }
    }

    return (
        <>
            <Head title={project.name} />
            <AdminShell current="projects" user={user}>
                <main className="min-w-0 py-7 lg:py-9">
                    <div className="page-container min-w-0">
                        {typeof status === 'string' && (
                            <p
                                aria-live="polite"
                                className="mb-5 rounded-lg border border-line bg-neutral-soft px-4 py-3 text-sm font-medium"
                                role="status"
                            >
                                {status}
                            </p>
                        )}
                        <header className="flex min-w-0 flex-col gap-4 lg:flex-row lg:items-end lg:justify-between">
                            <div className="min-w-0">
                                <Link
                                    className="inline-flex min-h-9 items-center text-sm text-muted underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                    href="/admin/projects"
                                >
                                    All projects
                                </Link>
                                <div className="mt-2 flex min-w-0 flex-wrap items-center gap-3">
                                    <h1 className="break-words font-sans text-4xl tracking-[-0.045em] sm:text-5xl">
                                        {project.name}
                                    </h1>
                                    {is_admin && (
                                        <Link
                                            className="inline-flex min-h-10 items-center rounded-lg border border-line px-3 text-sm font-semibold hover:bg-neutral-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                            href={`/admin/projects/${project.id}/settings`}
                                        >
                                            Project settings
                                        </Link>
                                    )}
                                </div>
                                <p className="mt-2 text-sm text-muted">Project guidance and shared work.</p>
                            </div>
                            <Link
                                className="inline-flex min-h-11 items-center justify-center rounded-lg bg-ink px-4 text-sm font-semibold text-white hover:bg-[#3b3c37] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                href="#new-task"
                            >
                                Add task
                            </Link>
                        </header>

                        <form
                            className="mt-5 flex flex-col gap-2 sm:max-w-xl sm:flex-row"
                            onSubmit={search}
                            role="search"
                        >
                            <label className="sr-only" htmlFor="task-search">
                                Search tasks by name or description
                            </label>
                            <input
                                className="form-control min-h-11 min-w-0"
                                id="task-search"
                                onChange={(event) => setQuery(event.target.value)}
                                placeholder="Search tasks"
                                ref={searchInput}
                                type="search"
                                value={query}
                            />
                            <button
                                className="min-h-11 rounded-lg border border-line px-4 text-sm font-semibold hover:bg-neutral-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                type="submit"
                            >
                                Search
                            </button>
                        </form>

                        {noMatchingTasks && (
                            <section
                                aria-labelledby="task-search-empty-title"
                                className="mt-4 flex min-w-0 flex-col items-start gap-3 rounded-xl border border-dashed border-line bg-paper px-4 py-5 sm:flex-row sm:items-center sm:justify-between sm:px-5"
                                role="status"
                            >
                                <div className="min-w-0">
                                    <h2 className="break-words text-base font-semibold" id="task-search-empty-title">
                                        No matching tasks
                                    </h2>
                                    <p className="mt-1 break-words text-sm leading-6 text-muted">
                                        No tasks match “{filters.q}”. Clear the search to see all board tasks.
                                    </p>
                                </div>
                                <button
                                    className="inline-flex min-h-11 shrink-0 items-center justify-center rounded-lg bg-ink px-4 text-sm font-semibold text-white hover:bg-[#3b3c37] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                    onClick={clearSearch}
                                    type="button"
                                >
                                    Clear search
                                </button>
                            </section>
                        )}

                        <div className="mt-6 md:hidden">
                            <p aria-live="polite" className="text-xs font-medium text-muted">
                                Column {selectedColumnIndex + 1} of {columns.length}
                            </p>
                            <div className="mt-2 flex min-w-0 items-center gap-1">
                                <button
                                    aria-label="Previous board column"
                                    className="grid size-10 shrink-0 place-items-center rounded-lg border border-line bg-surface text-lg font-semibold focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink disabled:cursor-not-allowed disabled:opacity-50"
                                    disabled={selectedColumnIndex === 0}
                                    onClick={() => selectAdjacentColumn(-1)}
                                    type="button"
                                >
                                    <span aria-hidden="true">←</span>
                                </button>
                                <nav
                                    aria-label="Project board columns"
                                    className="flex min-w-0 flex-1 gap-2 overflow-x-auto px-1 pb-2"
                                    ref={columnNavigation}
                                >
                                    {columns.map((column) => (
                                        <button
                                            aria-pressed={selectedColumn === column.id}
                                            className={`min-h-11 shrink-0 rounded-lg border px-3 text-sm font-semibold focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink ${selectedColumn === column.id ? 'border-ink bg-ink text-white' : 'border-line bg-surface text-ink'}`}
                                            key={column.id}
                                            onClick={() => setSelectedColumn(column.id)}
                                            onFocus={(event) => keepColumnButtonVisible(event.currentTarget)}
                                            type="button"
                                        >
                                            {column.name}
                                            {column.name === 'Project'
                                                ? ` (${contexts.length})`
                                                : ` (${tasks.filter((task) => task.column_id === column.id).length})`}
                                        </button>
                                    ))}
                                </nav>
                                <button
                                    aria-label="Next board column"
                                    className="grid size-10 shrink-0 place-items-center rounded-lg border border-line bg-surface text-lg font-semibold focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink disabled:cursor-not-allowed disabled:opacity-50"
                                    disabled={selectedColumnIndex >= columns.length - 1}
                                    onClick={() => selectAdjacentColumn(1)}
                                    type="button"
                                >
                                    <span aria-hidden="true">→</span>
                                </button>
                            </div>
                        </div>

                        <div className="mt-3 grid min-w-0 gap-4 md:grid-cols-2 xl:grid-cols-4">
                            {columns.map((column) => {
                                const isProjectColumn = column.name === 'Project';
                                const columnTasks = tasks.filter((task) => task.column_id === column.id);
                                return (
                                    <section
                                        aria-labelledby={`column-${column.id}`}
                                        className={`${selectedColumn === column.id ? 'block' : 'hidden'} min-w-0 rounded-2xl border border-line bg-neutral-soft p-3 md:block`}
                                        key={column.id}
                                    >
                                        <header className="flex min-w-0 items-center justify-between gap-2 px-1 py-2">
                                            <h2
                                                className="min-w-0 break-words text-base font-semibold"
                                                id={`column-${column.id}`}
                                            >
                                                {column.name}
                                            </h2>
                                            <span
                                                className="shrink-0 rounded-full border border-line bg-surface px-2.5 py-1 text-xs font-medium text-muted"
                                                aria-label={`${isProjectColumn ? contexts.length : columnTasks.length} cards`}
                                            >
                                                {isProjectColumn ? contexts.length : columnTasks.length}
                                            </span>
                                        </header>
                                        {isProjectColumn ? (
                                            <div className="grid gap-3">
                                                <p className="rounded-lg border border-info/25 bg-info-soft px-3 py-2 text-xs leading-5 text-info">
                                                    Project guidance is shared with every member. Read these cards
                                                    before starting project tasks.
                                                </p>
                                                {contexts.map((card) => (
                                                    <article
                                                        className="min-w-0 rounded-xl border border-line bg-surface p-4"
                                                        key={card.id}
                                                    >
                                                        <h3 className="break-words font-semibold">{card.title}</h3>
                                                        <p className="mt-2 whitespace-pre-wrap break-words text-sm leading-6 text-muted">
                                                            {card.body}
                                                        </p>
                                                        {card.links.length > 0 && (
                                                            <ul className="mt-3 grid gap-2">
                                                                {card.links.map((link) => (
                                                                    <li key={link}>
                                                                        <a
                                                                            className="break-all text-sm font-medium text-info underline underline-offset-4"
                                                                            href={link}
                                                                            rel="noreferrer"
                                                                            target="_blank"
                                                                        >
                                                                            {link}
                                                                        </a>
                                                                    </li>
                                                                ))}
                                                            </ul>
                                                        )}
                                                        {card.attachments.map((file) => (
                                                            <ContextAttachmentRow
                                                                attachment={file}
                                                                key={file.id}
                                                                projectId={project.id}
                                                                cardId={card.id}
                                                                isAdmin={is_admin}
                                                            />
                                                        ))}
                                                        <p className="mt-3 text-xs text-muted">
                                                            By {card.author} · Edited by {card.editor}
                                                        </p>
                                                        <dl className="mt-2 grid gap-1 text-xs text-muted">
                                                            <div className="flex flex-wrap gap-x-1.5">
                                                                <dt className="font-medium">Created</dt>
                                                                <dd>
                                                                    <time dateTime={card.created_at}>
                                                                        {new Date(card.created_at).toLocaleString()}
                                                                    </time>
                                                                </dd>
                                                            </div>
                                                            <div className="flex flex-wrap gap-x-1.5">
                                                                <dt className="font-medium">Last changed</dt>
                                                                <dd>
                                                                    <time dateTime={card.updated_at}>
                                                                        {new Date(card.updated_at).toLocaleString()}
                                                                    </time>
                                                                </dd>
                                                            </div>
                                                        </dl>
                                                        {is_admin && <ContextEdit projectId={project.id} card={card} />}
                                                        {is_admin && (
                                                            <ContextArchiveAction card={card} projectId={project.id} />
                                                        )}
                                                        {is_admin && (
                                                            <ContextAttachmentUpload
                                                                projectId={project.id}
                                                                cardId={card.id}
                                                            />
                                                        )}
                                                    </article>
                                                ))}
                                                {contexts.length === 0 && (
                                                    <p className="rounded-xl border border-dashed border-line bg-surface p-4 text-sm leading-6 text-muted">
                                                        No project guidance yet. Add the overview and instructions
                                                        members need before work starts.
                                                    </p>
                                                )}
                                                {is_admin && (
                                                    <button
                                                        className="min-h-11 rounded-lg border border-line bg-surface px-3 text-sm font-semibold hover:bg-neutral-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                                        onClick={() => setContextOpen((open) => !open)}
                                                        type="button"
                                                    >
                                                        {contextOpen ? 'Close guidance form' : 'Add project guidance'}
                                                    </button>
                                                )}
                                                {contextOpen && is_admin && (
                                                    <form
                                                        className="grid gap-3 rounded-xl border border-line bg-surface p-4"
                                                        onSubmit={createContext}
                                                    >
                                                        <Field label="Guidance title" error={contextForm.errors.title}>
                                                            <input
                                                                aria-invalid={Boolean(contextForm.errors.title)}
                                                                className="form-control mt-1 min-h-11"
                                                                maxLength={200}
                                                                onChange={(event) =>
                                                                    contextForm.setData('title', event.target.value)
                                                                }
                                                                required
                                                                value={contextForm.data.title}
                                                            />
                                                        </Field>
                                                        <Field label="Guidance" error={contextForm.errors.body}>
                                                            <textarea
                                                                aria-invalid={Boolean(contextForm.errors.body)}
                                                                className="form-control mt-1 min-h-28"
                                                                maxLength={20000}
                                                                onChange={(event) =>
                                                                    contextForm.setData('body', event.target.value)
                                                                }
                                                                required
                                                                value={contextForm.data.body}
                                                            />
                                                        </Field>
                                                        <Field
                                                            label="Links (one HTTP or HTTPS URL per line)"
                                                            error={contextForm.errors.links}
                                                        >
                                                            <textarea
                                                                aria-invalid={Boolean(contextForm.errors.links)}
                                                                className="form-control mt-1 min-h-20"
                                                                maxLength={20000}
                                                                onChange={(event) =>
                                                                    contextForm.setData('links', event.target.value)
                                                                }
                                                                value={contextForm.data.links}
                                                            />
                                                        </Field>
                                                        <button
                                                            className="min-h-11 rounded-lg bg-ink px-3 text-sm font-semibold text-white disabled:opacity-60"
                                                            disabled={contextForm.processing}
                                                            type="submit"
                                                        >
                                                            Save guidance
                                                        </button>
                                                    </form>
                                                )}
                                            </div>
                                        ) : (
                                            <div className="grid gap-3">
                                                {columnTasks.map((task) => (
                                                    <article
                                                        className="min-w-0 rounded-xl border border-control-line bg-surface p-4"
                                                        key={task.id}
                                                    >
                                                        <Link
                                                            className="block break-words font-semibold hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                                            href={`/admin/projects/${project.id}/tasks/${task.id}`}
                                                        >
                                                            {task.title}
                                                        </Link>
                                                        {task.image_preview_path && (
                                                            <TaskThumbnail
                                                                name={task.title}
                                                                src={task.image_preview_path}
                                                            />
                                                        )}
                                                        <p className="mt-2 line-clamp-3 break-words text-sm leading-6 text-muted">
                                                            {task.description}
                                                        </p>
                                                        <div className="mt-3 flex flex-wrap gap-2 text-xs">
                                                            <span className="rounded-full border border-line px-2.5 py-1 font-medium">
                                                                {task.priority[0]?.toUpperCase()}
                                                                {task.priority.slice(1)}
                                                            </span>
                                                        </div>
                                                        <div className="mt-2 flex min-w-0 items-center gap-2">
                                                            <span
                                                                aria-hidden="true"
                                                                className="grid h-8 w-8 shrink-0 place-items-center rounded-full border border-line bg-neutral-soft text-[0.65rem] font-semibold text-ink"
                                                            >
                                                                {initials(task.assignee ?? task.creator)}
                                                            </span>
                                                            <span className="min-w-0 break-words text-xs leading-5 text-muted">
                                                                {task.assignee ?? task.creator}
                                                            </span>
                                                        </div>
                                                        <p className="mt-2 break-words text-xs leading-5 text-muted">
                                                            Created by {task.creator}
                                                            {task.assignee
                                                                ? ` · Assigned to ${task.assignee}`
                                                                : ' · Unassigned'}
                                                            {` · Edited by ${task.editor}`}
                                                        </p>
                                                        <div className="mt-3 grid gap-1 text-xs text-muted">
                                                            <time
                                                                dateTime={task.created_at}
                                                                title={new Date(task.created_at).toLocaleString()}
                                                            >
                                                                Created {new Date(task.created_at).toLocaleString()}
                                                            </time>
                                                            <time
                                                                dateTime={task.updated_at}
                                                                title={new Date(task.updated_at).toLocaleString()}
                                                            >
                                                                Last changed{' '}
                                                                {new Date(task.updated_at).toLocaleString()}
                                                            </time>
                                                        </div>
                                                        <label
                                                            className="mt-3 block text-xs font-semibold text-muted"
                                                            htmlFor={`move-${task.id}`}
                                                        >
                                                            Move to column
                                                        </label>
                                                        <select
                                                            className="form-control mt-1 min-h-10 text-sm"
                                                            id={`move-${task.id}`}
                                                            onChange={(event) =>
                                                                router.post(
                                                                    `/admin/projects/${project.id}/tasks/${task.id}/move`,
                                                                    { column_id: Number(event.target.value) },
                                                                )
                                                            }
                                                            value={task.column_id}
                                                        >
                                                            {columns
                                                                .filter((item) => item.name !== 'Project')
                                                                .map((item) => (
                                                                    <option key={item.id} value={item.id}>
                                                                        {item.name}
                                                                    </option>
                                                                ))}
                                                        </select>
                                                    </article>
                                                ))}
                                                {columnTasks.length === 0 && !noMatchingTasks && (
                                                    <p className="rounded-xl border border-dashed border-line bg-surface p-4 text-sm text-muted">
                                                        {isSearching
                                                            ? 'No matching tasks in this column.'
                                                            : 'No tasks in this column.'}
                                                    </p>
                                                )}
                                            </div>
                                        )}
                                    </section>
                                );
                            })}
                        </div>

                        <section className="mt-6 rounded-2xl border border-line bg-surface p-4 sm:p-6" id="new-task">
                            <h2 className="text-xl font-semibold">Add a task</h2>
                            <p className="mt-1 text-sm text-muted">
                                New tasks start in To Do. Project guidance is kept separate.
                            </p>
                            <form className="mt-4 grid gap-4 lg:grid-cols-2" onSubmit={createTask}>
                                <Field label="Task name" error={taskForm.errors.title}>
                                    <input
                                        aria-invalid={Boolean(taskForm.errors.title)}
                                        className="form-control mt-1 min-h-11"
                                        maxLength={200}
                                        onChange={(event) => taskForm.setData('title', event.target.value)}
                                        required
                                        value={taskForm.data.title}
                                    />
                                </Field>
                                <Field label="Priority" error={taskForm.errors.priority}>
                                    <select
                                        aria-invalid={Boolean(taskForm.errors.priority)}
                                        className="form-control mt-1 min-h-11"
                                        onChange={(event) => taskForm.setData('priority', event.target.value)}
                                        value={taskForm.data.priority}
                                    >
                                        <option value="low">Low</option>
                                        <option value="medium">Medium</option>
                                        <option value="top">Top</option>
                                        <option value="urgent">Urgent</option>
                                    </select>
                                </Field>
                                <Field label="Description" error={taskForm.errors.description}>
                                    <textarea
                                        aria-invalid={Boolean(taskForm.errors.description)}
                                        className="form-control mt-1 min-h-28"
                                        maxLength={20000}
                                        onChange={(event) => taskForm.setData('description', event.target.value)}
                                        required
                                        value={taskForm.data.description}
                                    />
                                </Field>
                                <Field label="Assign to" error={taskForm.errors.assigned_to}>
                                    <select
                                        aria-invalid={Boolean(taskForm.errors.assigned_to)}
                                        className="form-control mt-1 min-h-11"
                                        onChange={(event) => taskForm.setData('assigned_to', event.target.value)}
                                        value={taskForm.data.assigned_to}
                                    >
                                        <option value="">Unassigned</option>
                                        {members.map((member) => (
                                            <option key={member.user_id} value={member.user_id}>
                                                {member.name}
                                            </option>
                                        ))}
                                    </select>
                                </Field>
                                <div className="lg:col-span-2">
                                    <button
                                        className="min-h-11 rounded-lg bg-ink px-4 text-sm font-semibold text-white disabled:opacity-60"
                                        disabled={taskForm.processing}
                                        type="submit"
                                    >
                                        {taskForm.processing ? 'Saving task…' : 'Create task'}
                                    </button>
                                </div>
                            </form>
                        </section>

                        {is_admin && (
                            <section className="mt-5 rounded-2xl border border-line bg-surface p-4 sm:p-6">
                                <h2 className="text-lg font-semibold">Custom columns</h2>
                                <form className="mt-3 flex flex-col gap-2 sm:flex-row" onSubmit={addColumn}>
                                    <label className="sr-only" htmlFor="new-column">
                                        New column name
                                    </label>
                                    <input
                                        className="form-control min-h-11"
                                        id="new-column"
                                        maxLength={120}
                                        onChange={(event) => setColumnName(event.target.value)}
                                        placeholder="Column name"
                                        required
                                        value={columnName}
                                    />
                                    <button
                                        className="min-h-11 rounded-lg border border-line px-4 text-sm font-semibold hover:bg-neutral-soft"
                                        type="submit"
                                    >
                                        Add column
                                    </button>
                                </form>
                                <ul className="mt-4 grid gap-2">
                                    {columns
                                        .filter((column) => !column.is_builtin)
                                        .map((column, index, customColumns) => (
                                            <li className="rounded-xl border border-line bg-paper p-3" key={column.id}>
                                                <CustomColumnControls
                                                    column={column}
                                                    index={index}
                                                    projectId={project.id}
                                                    customCount={customColumns.length}
                                                />
                                            </li>
                                        ))}
                                </ul>
                            </section>
                        )}
                    </div>
                </main>
            </AdminShell>
        </>
    );
}

function initials(name: string) {
    return name
        .trim()
        .split(/\s+/)
        .slice(0, 2)
        .map((part) => part[0]?.toLocaleUpperCase() ?? '')
        .join('');
}

function Field({ children, error, label }: { children: ReactNode; error?: string; label: string }) {
    return (
        <label className="block min-w-0 text-sm font-semibold">
            {label}
            {children}
            {error && (
                <span className="mt-1 block text-sm font-normal text-danger" role="alert">
                    {error}
                </span>
            )}
        </label>
    );
}

function ContextAttachmentRow({
    attachment,
    cardId,
    isAdmin,
    projectId,
}: {
    attachment: ContextAttachment;
    cardId: number;
    isAdmin: boolean;
    projectId: number;
}) {
    const [previewAvailable, setPreviewAvailable] = useState(true);
    return (
        <div className="mt-3 min-w-0 rounded-lg border border-line bg-paper p-3">
            {attachment.thumbnail_path &&
                (previewAvailable ? (
                    <img
                        alt={`Preview of ${attachment.original_name}`}
                        className="mb-2 max-h-40 w-full rounded-lg border border-line object-contain"
                        onError={() => setPreviewAvailable(false)}
                        src={attachment.thumbnail_path}
                    />
                ) : (
                    <p className="mb-2 rounded-lg border border-line bg-surface p-3 text-xs text-muted">
                        Preview unavailable for {attachment.original_name}.
                    </p>
                ))}
            <a
                className="break-all text-sm font-medium text-info underline underline-offset-4"
                href={attachment.download_path}
            >
                {attachment.original_name}
            </a>
            <span className="ml-2 text-xs text-muted">({Math.ceil(attachment.size_bytes / 1024)} KB)</span>
            {isAdmin && (
                <button
                    className="ml-2 min-h-9 rounded-lg px-2 text-xs font-semibold text-danger underline underline-offset-4"
                    onClick={() => {
                        if (window.confirm(`Remove ${attachment.original_name}?`)) {
                            router.delete(
                                `/admin/projects/${projectId}/context/${cardId}/attachments/${attachment.id}`,
                                { preserveScroll: true },
                            );
                        }
                    }}
                    type="button"
                >
                    Remove
                </button>
            )}
        </div>
    );
}

function ContextAttachmentUpload({ projectId, cardId }: { projectId: number; cardId: number }) {
    const form = useForm<{ file: File | null }>({ file: null });
    return (
        <form
            className="mt-3 grid gap-2 border-t border-line pt-3"
            onSubmit={(event) => {
                event.preventDefault();
                if (!form.data.file) return;
                form.post(`/admin/projects/${projectId}/context/${cardId}/attachments`, {
                    forceFormData: true,
                    preserveScroll: true,
                    onSuccess: () => form.reset(),
                    onCancel: () => form.setError('file', 'Upload cancelled. You can retry or remove the file.'),
                    onHttpException: () => form.setError('file', 'Upload failed. Check the connection and retry.'),
                    onNetworkError: () => form.setError('file', 'Upload failed. Check the connection and retry.'),
                });
            }}
        >
            <label className="text-xs font-semibold" htmlFor={`context-file-${cardId}`}>
                Add a project file
                <input
                    aria-describedby={form.errors.file ? `context-file-error-${cardId}` : `context-file-help-${cardId}`}
                    aria-invalid={Boolean(form.errors.file)}
                    accept=".png,.jpg,.jpeg,.webp,.gif,.pdf,.txt,.md"
                    className="form-control mt-1 min-h-10 p-2 text-sm"
                    id={`context-file-${cardId}`}
                    onChange={(event) => {
                        form.clearErrors('file');
                        form.setData('file', event.target.files?.[0] ?? null);
                        event.target.value = '';
                    }}
                    type="file"
                />
            </label>
            <p className="text-xs leading-5 text-muted" id={`context-file-help-${cardId}`}>
                PNG, JPEG, WebP, GIF, PDF, TXT, or MD · up to 10 MiB.
            </p>
            {form.data.file && (
                <div className="flex min-w-0 items-center gap-2 text-xs text-muted">
                    <span className="min-w-0 flex-1 truncate">Selected: {form.data.file.name}</span>
                    {!form.processing && (
                        <button
                            className="min-h-9 rounded-lg px-2 font-semibold underline underline-offset-4"
                            onClick={() => form.setData('file', null)}
                            type="button"
                        >
                            Remove
                        </button>
                    )}
                </div>
            )}
            {form.progress && (
                <div aria-live="polite" className="grid gap-1 text-xs text-muted" role="status">
                    <span>
                        Uploading {form.data.file?.name}: {form.progress.percentage}%
                    </span>
                    <progress
                        aria-label={`Upload progress for ${form.data.file?.name ?? 'project file'}`}
                        className="w-full accent-ink"
                        max={100}
                        value={form.progress.percentage}
                    />
                </div>
            )}
            {form.errors.file && (
                <p className="text-sm text-danger" id={`context-file-error-${cardId}`} role="alert">
                    {form.errors.file}
                </p>
            )}
            <div className="flex flex-wrap gap-2">
                <button
                    className="min-h-10 rounded-lg border border-line px-3 text-sm font-semibold disabled:opacity-60"
                    disabled={!form.data.file || form.processing}
                    type="submit"
                >
                    {form.errors.file ? 'Retry upload' : 'Upload file'}
                </button>
                {form.processing && (
                    <button
                        className="min-h-10 rounded-lg px-3 text-sm font-semibold underline underline-offset-4"
                        onClick={() => form.cancel()}
                        type="button"
                    >
                        Cancel upload
                    </button>
                )}
            </div>
        </form>
    );
}

function ContextEdit({ projectId, card }: { projectId: number; card: ContextCard }) {
    const [editing, setEditing] = useState(false);
    const form = useForm<ContextData>({ title: card.title, body: card.body, links: card.links.join('\n') });
    return (
        <div className="mt-3 border-t border-line pt-3">
            <button
                className="min-h-9 text-xs font-semibold text-info underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                onClick={() => setEditing((value) => !value)}
                type="button"
            >
                {editing ? 'Cancel editing' : 'Edit guidance'}
            </button>
            {editing && (
                <form
                    className="mt-3 grid gap-3"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.put(`/admin/projects/${projectId}/context/${card.id}`, {
                            onSuccess: () => setEditing(false),
                        });
                    }}
                >
                    <label className="text-sm font-semibold">
                        Title
                        <input
                            className="form-control mt-1 min-h-10"
                            onChange={(event) => form.setData('title', event.target.value)}
                            required
                            value={form.data.title}
                        />
                    </label>
                    <label className="text-sm font-semibold">
                        Body
                        <textarea
                            className="form-control mt-1 min-h-24"
                            onChange={(event) => form.setData('body', event.target.value)}
                            required
                            value={form.data.body}
                        />
                    </label>
                    <label className="text-sm font-semibold">
                        Links (one HTTP or HTTPS URL per line)
                        <textarea
                            aria-invalid={Boolean(form.errors.links)}
                            className="form-control mt-1 min-h-20"
                            maxLength={20000}
                            onChange={(event) => form.setData('links', event.target.value)}
                            value={form.data.links}
                        />
                    </label>
                    {Object.values(form.errors).map((error) => (
                        <p className="text-sm text-danger" key={error}>
                            {error}
                        </p>
                    ))}
                    <button
                        className="min-h-10 rounded-lg border border-line text-sm font-semibold"
                        disabled={form.processing}
                        type="submit"
                    >
                        Save changes
                    </button>
                </form>
            )}
        </div>
    );
}

function ContextArchiveAction({ card, projectId }: { card: ContextCard; projectId: number }) {
    const trigger = useRef<HTMLButtonElement>(null);
    const [open, setOpen] = useState(false);
    const [busy, setBusy] = useState(false);
    const [error, setError] = useState('');

    function archive() {
        setBusy(true);
        setError('');
        router.delete(`/admin/projects/${projectId}/context/${card.id}`, {
            onError: () => setError('Project guidance could not be archived. Try again.'),
            onHttpException: () => setError('Project guidance could not be archived. Try again.'),
            onFinish: () => setBusy(false),
            onSuccess: () => {
                setOpen(false);
                setError('');
            },
        });
    }

    return (
        <>
            <div className="mt-3 border-t border-line pt-3">
                <button
                    className="inline-flex min-h-10 items-center rounded-lg border border-danger/45 bg-danger-soft px-3 text-sm font-semibold text-danger hover:bg-[#fbe6e4] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-danger"
                    onClick={() => {
                        setError('');
                        setOpen(true);
                    }}
                    ref={trigger}
                    type="button"
                >
                    Archive guidance
                </button>
            </div>
            <ConfirmActionDialog
                busy={busy}
                busyLabel="Archiving…"
                confirmLabel="Archive guidance"
                description={`Archive “${card.title}”? It will leave the active Project guidance lane. Its links and files will be retained.`}
                error={error}
                onConfirm={archive}
                onOpenChange={(nextOpen) => {
                    if (!nextOpen) setError('');
                    setOpen(nextOpen);
                }}
                open={open}
                title="Archive project guidance?"
                triggerRef={trigger}
            />
        </>
    );
}

function CustomColumnControls({
    column,
    customCount,
    index,
    projectId,
}: {
    column: Column;
    customCount: number;
    index: number;
    projectId: number;
}) {
    const [name, setName] = useState(column.name);
    return (
        <div className="flex min-w-0 flex-col gap-2 sm:flex-row sm:items-center">
            <form
                className="flex min-w-0 flex-1 gap-2"
                onSubmit={(event) => {
                    event.preventDefault();
                    router.put(`/admin/projects/${projectId}/columns/${column.id}`, { name });
                }}
            >
                <label className="sr-only" htmlFor={`custom-column-${column.id}`}>
                    Rename {column.name}
                </label>
                <input
                    className="form-control min-h-10 min-w-0"
                    id={`custom-column-${column.id}`}
                    maxLength={120}
                    onChange={(event) => setName(event.target.value)}
                    value={name}
                />
                <button
                    className="min-h-10 shrink-0 rounded-lg border border-line px-3 text-xs font-semibold"
                    type="submit"
                >
                    Rename
                </button>
            </form>
            <div className="flex gap-2">
                <button
                    aria-label={`Move ${column.name} left`}
                    className="min-h-10 rounded-lg border border-line px-3 text-xs font-semibold disabled:opacity-50"
                    disabled={index === 0}
                    onClick={() =>
                        router.post(`/admin/projects/${projectId}/columns/${column.id}/position`, {
                            position: 4 + index - 1,
                        })
                    }
                    type="button"
                >
                    Move left
                </button>
                <button
                    aria-label={`Move ${column.name} right`}
                    className="min-h-10 rounded-lg border border-line px-3 text-xs font-semibold disabled:opacity-50"
                    disabled={index === customCount - 1}
                    onClick={() =>
                        router.post(`/admin/projects/${projectId}/columns/${column.id}/position`, {
                            position: 4 + index + 1,
                        })
                    }
                    type="button"
                >
                    Move right
                </button>
                <button
                    className="min-h-10 rounded-lg border border-danger/40 px-3 text-xs font-semibold text-danger"
                    onClick={() => {
                        if (window.confirm(`Archive ${column.name}? Its tasks will move to To Do.`))
                            router.delete(`/admin/projects/${projectId}/columns/${column.id}`);
                    }}
                    type="button"
                >
                    Archive
                </button>
            </div>
        </div>
    );
}

function TaskThumbnail({ name, src }: { name: string; src: string }) {
    const [available, setAvailable] = useState(true);
    if (!available) {
        return (
            <p className="mt-3 rounded-lg border border-line bg-paper p-3 text-xs text-muted">
                Image preview unavailable.
            </p>
        );
    }
    return (
        <img
            alt={`Image attached to ${name}`}
            className="mt-3 max-h-36 w-full rounded-lg border border-line object-contain"
            onError={() => setAvailable(false)}
            src={src}
        />
    );
}
