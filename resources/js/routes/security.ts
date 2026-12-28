import { route } from '@/lib/route';

export const edit = route('get', '/settings/security');
export const updatePassword = route('put', '/settings/password');
