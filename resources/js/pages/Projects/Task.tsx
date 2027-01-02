import { Head, Link, router, useForm } from '@inertiajs/react';
import type { CancelToken } from '@inertiajs/core';
import { useEffect, useRef, useState } from 'react';
import type { FormEvent } from 'react';

import { AdminShell } from '../../components/AdminShell';

interface Project {
    id: number;
    name: string;
}
interface Column {
    id: number;
    name: string;
    is_builtin: boolean;
}
interface Task {
    id: number;
    title: string;
    description: string;
    column_id: number;
    created_by: number;
    creator: string;
    assigned_to: number | null;
    assignee: string | null;
    edited_by: number;
    editor: string;
    priority: string;
    created_at: string;
    updated_at: string;
}
interface Comment {
    id: number;
    author_id: number;
    author: string;
    body: string;
    created_at: string;
    updated_at: string;
}
interface Attachment {
    id: number;
    original_name: string;
    content_type: string;
    size_bytes: number;
    download_path: string;
    thumbnail_path: string | null;
}
interface Props {
    user: string;
    current_user_id: number;
    project: Project;
    task: Task;
    columns: Column[];
    comments: Comment[];
    attachments: Attachment[];
}
interface TaskData {
    title: string;
    description: string;
    priority: string;
    assigned_to: string;
}
interface CommentData {
    body: string;
}
interface UploadEntry {
    id: number;
    file: File;
    status: 'ready' | 'uploading' | 'failed' | 'cancelled';
    percentage: number;
    previewUrl?: string;
    error?: string;
    canRetry: boolean;
}

export default function TaskPage({ attachments, columns, comments, current_user_id, project, task, user }: Props) {
    const form = useForm<TaskData>({
        title: task.title,
        description: task.description,
        priority: task.priority,
        assigned_to: task.assigned_to?.toString() ?? '',
    });
    const commentForm = useForm<CommentData>({ body: '' });
    const [successMessage, setSuccessMessage] = useState('');
    const [uploads, setUploads] = useState<UploadEntry[]>([]);
    const nextUploadId = useRef(0);
    const uploadTokens = useRef(new Map<number, CancelToken>());
    const previewUrls = useRef(new Map<number, string>());
    const activeUpload = useRef<number | null>(null);
    useEffect(
        () => () => {
            for (const previewUrl of previewUrls.current.values()) URL.revokeObjectURL(previewUrl);
            previewUrls.current.clear();
        },
        [],
    );
    function saveTask(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        setSuccessMessage('');
        form.put(`/admin/projects/${project.id}/tasks/${task.id}`, {
            onSuccess: () => setSuccessMessage('Task saved.'),
        });
    }
    function addComment(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        setSuccessMessage('');
        commentForm.post(`/admin/projects/${project.id}/tasks/${task.id}/comments`, {
            onSuccess: () => {
                commentForm.reset();
                setSuccessMessage('Comment posted.');
            },
        });
    }
    function chooseFiles(files: FileList | null) {
        if (!files) return;
        const newUploads = Array.from(files).map((file) => {
            let error: string | undefined;
            const extension = file.name.split('.').pop()?.toLowerCase() ?? '';
            const image = ['png', 'jpg', 'jpeg', 'webp', 'gif'].includes(extension);
            const allowed = image || ['pdf', 'txt', 'md'].includes(extension);
            if (!file.size) error = 'This file is empty. Choose another file.';
            else if (file.size > 10 * 1024 * 1024) error = 'This file is over the 10 MiB limit. Choose a smaller file.';
            else if (!allowed) error = 'Choose a PNG, JPEG, WebP, GIF, PDF, TXT, or MD file.';
            const id = nextUploadId.current++;
            const previewUrl = image ? URL.createObjectURL(file) : undefined;
            if (previewUrl) previewUrls.current.set(id, previewUrl);
            return {
                id,
                file,
                status: error ? ('failed' as const) : ('ready' as const),
                percentage: 0,
                previewUrl,
                error,
                canRetry: !error,
            };
        });
        setUploads((current) => [...current, ...newUploads]);
    }
    function uploadFile(upload: UploadEntry) {
        if (activeUpload.current !== null) return;
        activeUpload.current = upload.id;
        setUploads((current) =>
            current.map((entry) =>
                entry.id === upload.id ? { ...entry, status: 'uploading', percentage: 0, error: undefined } : entry,
            ),
        );
        router.post(
            `/admin/projects/${project.id}/tasks/${task.id}/attachments`,
            { file: upload.file },
            {
                forceFormData: true,
                preserveState: true,
                preserveScroll: true,
                onCancelToken: (token) => uploadTokens.current.set(upload.id, token),
                onProgress: (progress) => {
                    if (!progress || progress.percentage === null) return;
                    setUploads((current) =>
                        current.map((entry) =>
                            entry.id === upload.id ? { ...entry, percentage: progress.percentage ?? 0 } : entry,
                        ),
                    );
                },
                onSuccess: () => {
                    const previewUrl = previewUrls.current.get(upload.id);
                    if (previewUrl) URL.revokeObjectURL(previewUrl);
                    previewUrls.current.delete(upload.id);
                    setUploads((current) => current.filter((entry) => entry.id !== upload.id));
                },
                onError: (errors) => {
                    setUploads((current) =>
                        current.map((entry) =>
                            entry.id === upload.id
                                ? {
                                      ...entry,
                                      status: 'failed',
                                      error:
                                          typeof errors.file === 'string' ? errors.file : 'Upload failed. Try again.',
                                      canRetry: true,
                                  }
                                : entry,
                        ),
                    );
                },
                onCancel: () => {
                    setUploads((current) =>
                        current.map((entry) =>
                            entry.id === upload.id
                                ? { ...entry, status: 'cancelled', percentage: 0, error: undefined, canRetry: true }
                                : entry,
                        ),
                    );
                },
                onHttpException: () => {
                    setUploads((current) =>
                        current.map((entry) =>
                            entry.id === upload.id
                                ? {
                                      ...entry,
                                      status: 'failed',
                                      error: 'Upload failed. Check the connection and retry.',
                                      canRetry: true,
                                  }
                                : entry,
                        ),
                    );
                },
                onNetworkError: () => {
                    setUploads((current) =>
                        current.map((entry) =>
                            entry.id === upload.id
                                ? {
                                      ...entry,
                                      status: 'failed',
                                      error: 'Upload failed. Check the connection and retry.',
                                      canRetry: true,
                                  }
                                : entry,
                        ),
                    );
                },
                onFinish: () => {
                    uploadTokens.current.delete(upload.id);
                    if (activeUpload.current === upload.id) activeUpload.current = null;
                },
            },
        );
    }
    function removeQueuedFile(id: number) {
        if (uploads.some((entry) => entry.id === id && entry.status === 'uploading')) return;
        const previewUrl = previewUrls.current.get(id);
        if (previewUrl) URL.revokeObjectURL(previewUrl);
        previewUrls.current.delete(id);
        setUploads((current) => current.filter((entry) => entry.id !== id));
    }
    function cancelUpload(id: number) {
        uploadTokens.current.get(id)?.cancel();
    }
    function deleteTask() {
        if (window.confirm(`Delete “${task.title}”? This also deletes its comments and attachments.`))
            router.delete(`/admin/projects/${project.id}/tasks/${task.id}`);
    }
    return (
        <>
            <Head title={`${task.title} · ${project.name}`} />
            <AdminShell current="projects" user={user}>
                <main className="py-8 lg:py-10">
                    <div className="page-container max-w-5xl">
                        <Link
                            className="inline-flex min-h-11 items-center text-sm text-muted underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                            href={`/admin/projects/${project.id}`}
                        >
                            ← Back to {project.name}
                        </Link>
                        <p aria-atomic="true" aria-live="polite" className="sr-only" role="status">
                            {successMessage}
                        </p>
                        <header className="mt-5 flex flex-col gap-3 sm:flex-row sm:items-start sm:justify-between">
                            <div>
                                <p className="text-xs font-semibold tracking-[0.18em] text-muted">PROJECT TASK</p>
                                <h1 className="mt-2 break-words font-sans text-4xl tracking-[-0.045em] sm:text-5xl">
                                    {task.title}
                                </h1>
                                <p className="mt-2 text-sm text-muted">
                                    Created by {task.creator} · Edited by {task.editor}
                                </p>
                            </div>
                            <button
                                className="min-h-11 rounded-lg border border-danger/40 px-4 text-sm font-semibold text-danger hover:bg-danger-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-danger"
                                onClick={deleteTask}
                                type="button"
                            >
                                Delete task
                            </button>
                        </header>
                        <section className="mt-6 grid gap-5 lg:grid-cols-[minmax(0,1.5fr)_minmax(17rem,0.8fr)]">
                            <form
                                className="min-w-0 rounded-2xl border border-line bg-surface p-5 sm:p-6"
                                onSubmit={saveTask}
                            >
                                <h2 className="text-xl font-semibold">Task details</h2>
                                <div className="mt-4 grid gap-4">
                                    <label className="text-sm font-semibold">
                                        Name
                                        <input
                                            className="form-control mt-1 min-h-11"
                                            maxLength={200}
                                            onChange={(event) => form.setData('title', event.target.value)}
                                            required
                                            value={form.data.title}
                                        />
                                    </label>
                                    <label className="text-sm font-semibold">
                                        Description
                                        <textarea
                                            className="form-control mt-1 min-h-36"
                                            maxLength={20000}
                                            onChange={(event) => form.setData('description', event.target.value)}
                                            required
                                            value={form.data.description}
                                        />
                                    </label>
                                    <label className="text-sm font-semibold">
                                        Priority
                                        <select
                                            className="form-control mt-1 min-h-11"
                                            onChange={(event) => form.setData('priority', event.target.value)}
                                            value={form.data.priority}
                                        >
                                            <option value="low">Low</option>
                                            <option value="medium">Medium</option>
                                            <option value="top">Top</option>
                                            <option value="urgent">Urgent</option>
                                        </select>
                                    </label>
                                    {Object.values(form.errors).map((error) => (
                                        <p className="text-sm text-danger" key={error} role="alert">
                                            {error}
                                        </p>
                                    ))}
                                    <button
                                        className="min-h-11 w-fit rounded-lg bg-ink px-4 text-sm font-semibold text-white disabled:opacity-60"
                                        disabled={form.processing}
                                        type="submit"
                                    >
                                        Save task
                                    </button>
                                </div>
                            </form>
                            <aside className="grid content-start gap-5">
                                <section className="rounded-2xl border border-line bg-surface p-5">
                                    <h2 className="text-lg font-semibold">Column</h2>
                                    <label className="mt-3 block text-sm font-semibold" htmlFor="task-column">
                                        Move task
                                        <select
                                            className="form-control mt-1 min-h-11"
                                            id="task-column"
                                            onChange={(event) =>
                                                router.post(`/admin/projects/${project.id}/tasks/${task.id}/move`, {
                                                    column_id: Number(event.target.value),
                                                })
                                            }
                                            value={task.column_id}
                                        >
                                            {columns
                                                .filter((column) => column.name !== 'Project')
                                                .map((column) => (
                                                    <option key={column.id} value={column.id}>
                                                        {column.name}
                                                    </option>
                                                ))}
                                        </select>
                                    </label>
                                    <p className="mt-3 text-xs leading-5 text-muted">
                                        Created {new Date(task.created_at).toLocaleString()}
                                        <br />
                                        Last changed {new Date(task.updated_at).toLocaleString()}
                                    </p>
                                </section>
                                <section className="rounded-2xl border border-line bg-surface p-5">
                                    <h2 className="text-lg font-semibold">Attachments</h2>
                                    {attachments.length === 0 ? (
                                        <p className="mt-2 text-sm text-muted">No files attached.</p>
                                    ) : (
                                        <ul className="mt-3 grid gap-3">
                                            {attachments.map((file) => (
                                                <li
                                                    className="min-w-0 rounded-lg border border-line bg-paper p-3"
                                                    key={file.id}
                                                >
                                                    {file.thumbnail_path && (
                                                        <AttachmentPreview
                                                            name={file.original_name}
                                                            src={file.thumbnail_path}
                                                        />
                                                    )}
                                                    <a
                                                        className="break-all text-sm font-medium text-info underline underline-offset-4"
                                                        href={file.download_path}
                                                    >
                                                        {file.original_name}
                                                    </a>{' '}
                                                    <span className="text-xs text-muted">
                                                        ({Math.ceil(file.size_bytes / 1024)} KB)
                                                    </span>
                                                    <button
                                                        className="ml-2 min-h-9 rounded-lg px-2 text-xs font-semibold text-danger underline underline-offset-4"
                                                        onClick={() => {
                                                            if (window.confirm(`Remove ${file.original_name}?`))
                                                                router.delete(
                                                                    `/admin/projects/${project.id}/tasks/${task.id}/attachments/${file.id}`,
                                                                );
                                                        }}
                                                        type="button"
                                                    >
                                                        Remove
                                                    </button>
                                                </li>
                                            ))}
                                        </ul>
                                    )}
                                    <div className="mt-4 grid gap-3">
                                        <label className="text-sm font-semibold" htmlFor="task-file">
                                            Attach a file
                                            <input
                                                accept=".png,.jpg,.jpeg,.webp,.gif,.pdf,.txt,.md"
                                                className="form-control mt-1 min-h-11 p-2 text-sm"
                                                id="task-file"
                                                multiple
                                                onChange={(event) => {
                                                    chooseFiles(event.target.files);
                                                    event.target.value = '';
                                                }}
                                                type="file"
                                            />
                                        </label>
                                        <p className="text-xs leading-5 text-muted" id="task-file-help">
                                            Select files to stage them before upload. PNG, JPEG, WebP, GIF, PDF, TXT, or
                                            MD · up to 10 MiB each.
                                        </p>
                                        {uploads.length > 0 && (
                                            <ul aria-label="Files ready to upload" className="grid gap-2">
                                                {uploads.map((upload) => (
                                                    <li
                                                        className="min-w-0 rounded-lg border border-line bg-paper p-3"
                                                        key={upload.id}
                                                    >
                                                        {upload.previewUrl && (
                                                            <QueuedPreview
                                                                name={upload.file.name}
                                                                src={upload.previewUrl}
                                                            />
                                                        )}
                                                        <p className="break-all text-sm font-medium">
                                                            {upload.file.name}
                                                        </p>
                                                        <p
                                                            aria-live="polite"
                                                            className="mt-1 text-xs text-muted"
                                                            role="status"
                                                        >
                                                            {Math.ceil(upload.file.size / 1024)} KB ·{' '}
                                                            {upload.status === 'ready' && 'Ready to upload'}
                                                            {upload.status === 'uploading' &&
                                                                `Uploading ${upload.percentage}%`}
                                                            {upload.status === 'cancelled' &&
                                                                'Upload cancelled. Retry or remove this file.'}
                                                            {upload.status === 'failed' &&
                                                                (upload.canRetry
                                                                    ? 'Upload failed. Retry or remove this file.'
                                                                    : 'This file cannot be uploaded. Remove it to choose another file.')}
                                                        </p>
                                                        {upload.status === 'uploading' && (
                                                            <progress
                                                                aria-label={`Upload progress for ${upload.file.name}`}
                                                                className="mt-2 w-full accent-ink"
                                                                max={100}
                                                                value={upload.percentage}
                                                            />
                                                        )}
                                                        {upload.error && (
                                                            <p className="mt-2 text-sm text-danger" role="alert">
                                                                {upload.error}
                                                            </p>
                                                        )}
                                                        <div
                                                            aria-live="polite"
                                                            className="mt-2 flex flex-wrap gap-2"
                                                            role="status"
                                                        >
                                                            {upload.status === 'uploading' ? (
                                                                <button
                                                                    className="min-h-9 rounded-lg px-2 text-xs font-semibold underline underline-offset-4"
                                                                    onClick={() => cancelUpload(upload.id)}
                                                                    type="button"
                                                                >
                                                                    Cancel upload
                                                                </button>
                                                            ) : (
                                                                <button
                                                                    className="min-h-9 rounded-lg border border-line px-3 text-xs font-semibold disabled:opacity-60"
                                                                    disabled={
                                                                        activeUpload.current !== null ||
                                                                        !upload.canRetry
                                                                    }
                                                                    onClick={() => uploadFile(upload)}
                                                                    type="button"
                                                                >
                                                                    {upload.status === 'ready'
                                                                        ? 'Upload file'
                                                                        : upload.canRetry
                                                                          ? 'Retry upload'
                                                                          : 'Choose another file'}
                                                                </button>
                                                            )}
                                                            {upload.status !== 'uploading' && (
                                                                <button
                                                                    className="min-h-9 rounded-lg px-2 text-xs font-semibold underline underline-offset-4"
                                                                    onClick={() => removeQueuedFile(upload.id)}
                                                                    type="button"
                                                                >
                                                                    Remove before upload
                                                                </button>
                                                            )}
                                                        </div>
                                                    </li>
                                                ))}
                                            </ul>
                                        )}
                                    </div>
                                </section>
                            </aside>
                        </section>
                        <section className="mt-5 rounded-2xl border border-line bg-surface p-5 sm:p-6">
                            <h2 className="text-xl font-semibold">Comments</h2>
                            {comments.length === 0 ? (
                                <p className="mt-2 text-sm text-muted">No comments yet.</p>
                            ) : (
                                <ol className="mt-4 grid gap-3">
                                    {comments.map((comment) => (
                                        <CommentEntry
                                            comment={comment}
                                            currentUserId={current_user_id}
                                            key={comment.id}
                                            projectId={project.id}
                                            taskId={task.id}
                                        />
                                    ))}
                                </ol>
                            )}
                            <form className="mt-5 grid gap-3" onSubmit={addComment}>
                                <label className="text-sm font-semibold" htmlFor="comment-body">
                                    Add a comment
                                    <textarea
                                        aria-describedby={commentForm.errors.body ? 'comment-error' : undefined}
                                        aria-invalid={Boolean(commentForm.errors.body)}
                                        className="form-control mt-1 min-h-24"
                                        id="comment-body"
                                        maxLength={10000}
                                        onChange={(event) => commentForm.setData('body', event.target.value)}
                                        required
                                        value={commentForm.data.body}
                                    />
                                </label>
                                {commentForm.errors.body && (
                                    <p className="text-sm text-danger" id="comment-error" role="alert">
                                        {commentForm.errors.body}
                                    </p>
                                )}
                                <button
                                    className="min-h-11 w-fit rounded-lg border border-line px-4 text-sm font-semibold hover:bg-neutral-soft disabled:opacity-60"
                                    disabled={commentForm.processing}
                                    type="submit"
                                >
                                    Post comment
                                </button>
                            </form>
                        </section>
                    </div>
                </main>
            </AdminShell>
        </>
    );
}

function AttachmentPreview({ name, src }: { name: string; src: string }) {
    const [available, setAvailable] = useState(true);
    if (!available)
        return (
            <p className="mb-2 rounded-lg border border-line bg-surface p-3 text-xs text-muted">
                Preview unavailable for {name}.
            </p>
        );
    return (
        <img
            alt={`Preview of ${name}`}
            className="mb-2 max-h-40 w-full rounded-lg border border-line object-contain"
            onError={() => setAvailable(false)}
            src={src}
        />
    );
}

function QueuedPreview({ name, src }: { name: string; src: string }) {
    const [available, setAvailable] = useState(true);
    if (!available)
        return (
            <p className="mb-2 rounded-lg border border-line bg-surface p-3 text-xs text-muted">
                Preview unavailable for {name}.
            </p>
        );
    return (
        <img
            alt={`Preview of ${name}`}
            className="mb-2 max-h-40 w-full rounded-lg border border-line object-contain"
            onError={() => setAvailable(false)}
            src={src}
        />
    );
}

function CommentEntry({
    comment,
    currentUserId,
    projectId,
    taskId,
}: {
    comment: Comment;
    currentUserId: number;
    projectId: number;
    taskId: number;
}) {
    const [editing, setEditing] = useState(false);
    const form = useForm<CommentData>({ body: comment.body });
    function removeComment() {
        if (window.confirm('Delete this comment?'))
            router.delete(`/admin/projects/${projectId}/tasks/${taskId}/comments/${comment.id}`);
    }
    return (
        <li className="rounded-xl border border-line bg-paper p-4">
            {editing ? (
                <form
                    className="grid gap-3"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.put(`/admin/projects/${projectId}/tasks/${taskId}/comments/${comment.id}`, {
                            onSuccess: () => setEditing(false),
                        });
                    }}
                >
                    <label className="text-sm font-semibold">
                        Edit comment
                        <textarea
                            aria-invalid={Boolean(form.errors.body)}
                            className="form-control mt-1 min-h-24"
                            maxLength={10000}
                            onChange={(event) => form.setData('body', event.target.value)}
                            required
                            value={form.data.body}
                        />
                    </label>
                    {form.errors.body && (
                        <p className="text-sm text-danger" role="alert">
                            {form.errors.body}
                        </p>
                    )}
                    <div className="flex gap-2">
                        <button
                            className="min-h-10 rounded-lg border border-line px-3 text-sm font-semibold"
                            disabled={form.processing}
                            type="submit"
                        >
                            Save comment
                        </button>
                        <button
                            className="min-h-10 rounded-lg px-3 text-sm font-semibold"
                            onClick={() => setEditing(false)}
                            type="button"
                        >
                            Cancel
                        </button>
                    </div>
                </form>
            ) : (
                <p className="whitespace-pre-wrap break-words text-sm leading-6">{comment.body}</p>
            )}
            <div className="mt-2 flex flex-wrap items-center justify-between gap-2">
                <p className="text-xs text-muted">
                    {comment.author} · {new Date(comment.created_at).toLocaleString()}
                </p>
                {comment.author_id === currentUserId && (
                    <div className="flex gap-2">
                        <button
                            className="min-h-9 px-2 text-xs font-semibold text-info underline underline-offset-4"
                            onClick={() => setEditing((value) => !value)}
                            type="button"
                        >
                            {editing ? 'Cancel' : 'Edit'}
                        </button>
                        <button
                            className="min-h-9 px-2 text-xs font-semibold text-danger underline underline-offset-4"
                            onClick={removeComment}
                            type="button"
                        >
                            Delete
                        </button>
                    </div>
                )}
            </div>
        </li>
    );
}
