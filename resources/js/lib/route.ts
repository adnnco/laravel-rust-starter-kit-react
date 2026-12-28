type Method = 'get' | 'post' | 'put' | 'patch' | 'delete';

/** Describe a server route: call it for a link's `href`, or spread `.form()` onto Inertia's `<Form>`. */
export function route<M extends Method>(method: M, url: string) {
    return Object.assign(() => ({ url, method }), {
        form: () => ({ action: url, method }),
    });
}
