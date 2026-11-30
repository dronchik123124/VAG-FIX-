import { dev } from '$app/env';
import { error } from '@sveltejs/kit';

// Reference pages for developers; release builds answer 404.
export function load() {
  if (!dev && import.meta.env.TAURI_ENV_DEBUG !== 'true') error(404);
}
