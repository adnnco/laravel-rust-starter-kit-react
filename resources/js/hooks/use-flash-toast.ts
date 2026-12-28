import { router } from '@inertiajs/react';
import { useEffect } from 'react';
import { toast } from 'sonner';
import type { FlashToast } from '@/types/ui';

const toastTypes: unknown[] = ['success', 'info', 'warning', 'error'] satisfies FlashToast['type'][];

export function useFlashToast(): void {
    useEffect(() => {
        return router.on('flash', (event) => {
            const data = event.detail.flash.toast;

            if (isFlashToast(data)) {
                toast[data.type](data.message);
            }
        });
    }, []);
}

function isFlashToast(value: unknown): value is FlashToast {
    return (
        typeof value === 'object' &&
        value !== null &&
        'type' in value &&
        toastTypes.includes(value.type) &&
        'message' in value &&
        typeof value.message === 'string'
    );
}
