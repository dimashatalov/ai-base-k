import { AlertDialog } from '@base-ui/react/alert-dialog';
import { useRef } from 'react';
import type { RefObject } from 'react';

interface ConfirmActionDialogProps {
    open: boolean;
    busy: boolean;
    error: string;
    title: string;
    description: string;
    confirmLabel: string;
    busyLabel: string;
    triggerRef: RefObject<HTMLElement | null>;
    confirmTone?: 'danger' | 'primary';
    onOpenChange: (open: boolean) => void;
    onConfirm: () => void;
}

export function ConfirmActionDialog({
    busy,
    busyLabel,
    confirmLabel,
    confirmTone = 'danger',
    description,
    error,
    onConfirm,
    onOpenChange,
    open,
    title,
    triggerRef,
}: ConfirmActionDialogProps) {
    const cancelRef = useRef<HTMLButtonElement | null>(null);

    return (
        <AlertDialog.Root
            open={open}
            onOpenChange={(nextOpen) => {
                if (!busy) onOpenChange(nextOpen);
            }}
        >
            <AlertDialog.Portal>
                <AlertDialog.Backdrop className="fixed inset-0 z-40 bg-ink/45 transition-opacity duration-150 data-ending-style:opacity-0 data-starting-style:opacity-0" />
                <AlertDialog.Popup
                    className="fixed left-1/2 top-1/2 z-50 flex max-h-[calc(100dvh-2rem)] w-[calc(100%-2rem)] max-w-lg -translate-x-1/2 -translate-y-1/2 flex-col gap-5 overflow-y-auto rounded-2xl border border-line bg-surface p-5 text-ink shadow-xl sm:p-7"
                    finalFocus={triggerRef}
                    initialFocus={cancelRef}
                >
                    <div>
                        <AlertDialog.Title className="text-xl font-semibold tracking-tight">{title}</AlertDialog.Title>
                        <AlertDialog.Description className="mt-2 text-sm leading-6 text-muted">
                            {description}
                        </AlertDialog.Description>
                    </div>
                    {error && (
                        <p
                            className="rounded-lg border border-danger/30 bg-danger-soft px-3 py-2 text-sm text-danger"
                            role="alert"
                        >
                            {error}
                        </p>
                    )}
                    <div className="flex flex-wrap justify-end gap-3">
                        <AlertDialog.Close
                            className="inline-flex min-h-11 items-center rounded-lg border border-line bg-surface px-4 py-2 text-sm font-medium hover:bg-neutral-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink disabled:cursor-wait disabled:opacity-60"
                            disabled={busy}
                            ref={cancelRef}
                        >
                            Cancel
                        </AlertDialog.Close>
                        <button
                            className={`inline-flex min-h-11 items-center rounded-lg px-4 py-2 text-sm font-semibold text-white focus-visible:outline-2 focus-visible:outline-offset-2 disabled:cursor-wait disabled:opacity-60 ${confirmTone === 'danger' ? 'bg-danger hover:bg-[#701e1b] focus-visible:outline-danger' : 'bg-ink hover:bg-ink/90 focus-visible:outline-ink'}`}
                            disabled={busy}
                            onClick={onConfirm}
                            type="button"
                        >
                            {busy ? busyLabel : confirmLabel}
                        </button>
                    </div>
                </AlertDialog.Popup>
            </AlertDialog.Portal>
        </AlertDialog.Root>
    );
}
