import { route } from '@/lib/route';

export const enable = route('post', '/user/two-factor-authentication');
export const confirm = route('post', '/user/confirmed-two-factor-authentication');
export const disable = route('delete', '/user/two-factor-authentication');
export const regenerateRecoveryCodes = route('post', '/user/two-factor-recovery-codes');
