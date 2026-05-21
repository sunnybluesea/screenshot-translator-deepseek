const BASE = window.location.origin;

export async function api<T = any>(
  command: string,
  body?: any
): Promise<T> {
  const res = await fetch(`${BASE}/api/${command}`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: body !== undefined ? JSON.stringify(body) : undefined,
  });
  if (!res.ok) {
    let msg: string;
    try {
      const err = await res.json();
      msg = err.error || `HTTP ${res.status}`;
    } catch {
      msg = `HTTP ${res.status}`;
    }
    throw new Error(msg);
  }
  return res.json();
}
