import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { COMMANDS } from './types';

const RETRY_DELAY_MS = 50;
const MAX_RETRIES = 100;

async function pingBackend(): Promise<void> {
  await invoke(COMMANDS.listProjects, { include_archived: false });
}

export async function waitForBackend(): Promise<void> {
  for (let attempt = 0; attempt < MAX_RETRIES; attempt += 1) {
    try {
      await pingBackend();
      return;
    } catch (error) {
      const message = String(error);
      if (!message.includes('state not managed')) {
        throw error;
      }
      await new Promise((resolve) => setTimeout(resolve, RETRY_DELAY_MS));
    }
  }

  await new Promise<void>((resolve, reject) => {
    const timeout = setTimeout(() => {
      reject(new Error('Backend not ready'));
    }, 10_000);

    listen('backend-ready', () => {
      clearTimeout(timeout);
      pingBackend().then(resolve).catch(reject);
    });
  });
}
