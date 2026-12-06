/** `fetch` for JSON endpoints, sending the session's CSRF token the way the framework expects. */
function csrfToken() {
    const cookie = document.cookie.split('; ').find((entry) => entry.startsWith('XSRF-TOKEN='));
    return cookie ? decodeURIComponent(cookie.split('=')[1]) : '';
}

export class HttpError extends Error {
    constructor(
        message: string,
        public status: number,
        public errors: Record<string, string[] | string> = {},
    ) {
        super(message);
    }
}

export async function request<T>(method: string, url: string, body?: FormData | object): Promise<T> {
    const headers: Record<string, string> = { Accept: 'application/json', 'X-XSRF-TOKEN': csrfToken() };
    let payload: BodyInit | undefined;

    if (body instanceof FormData) payload = body;
    else if (body) {
        headers['Content-Type'] = 'application/json';
        payload = JSON.stringify(body);
    }

    const response = await fetch(url, { method, headers, body: payload, credentials: 'same-origin' });
    const data = await response.json().catch(() => ({}));

    if (!response.ok) {
        const errors = (data as { errors?: Record<string, string[]> }).errors ?? {};
        const first = Object.values(errors)[0];
        throw new HttpError(
            (Array.isArray(first) ? first[0] : first) ??
                (data as { message?: string }).message ??
                `Request failed (${response.status})`,
            response.status,
            errors,
        );
    }

    return data as T;
}
