<script lang="ts">
  import * as api from '../../lib/api';
  import Button from '../../widgets/Button.svelte';
  import Spinner from '../../widgets/Spinner.svelte';
  import TextField from '../../widgets/TextField.svelte';
  import ErrorBanner from '../../widgets/forms/ErrorBanner.svelte';
  import SecretField from '../../widgets/forms/SecretField.svelte';
  import { errorOf, friendlyServerError, normalizeUrl, validateUrl, withTimeout } from '../settings/connection';

  let url = $state('');
  let username = $state('');
  let password = $state('');
  let connecting = $state(false);
  let error = $state<string | null>(null);
  let errors = $state<{ url: string | null; username: string | null; password: string | null }>({
    url: null,
    username: null,
    password: null,
  });

  async function connect(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (connecting) return;
    errors = {
      url: validateUrl(url),
      username: username.trim() === '' ? 'Required' : null,
      password: password === '' ? 'Required' : null,
    };
    if (errors.url || errors.username || errors.password) return;

    connecting = true;
    error = null;
    const u = normalizeUrl(url);
    const user = username.trim();
    try {
      await withTimeout(api.serverTest(u, user, password));
    } catch (err) {
      connecting = false;
      error = friendlyServerError(errorOf(err), '. ');
      return;
    }

    let host = '';
    try {
      host = new URL(u).hostname;
    } catch {
      host = '';
    }
    try {
      // The shell swaps to the library once `server-changed` lands. Reset the
      // spinner anyway so it can't get stuck if that stalls.
      await api.serverAdd(host || u, u, user, password);
      connecting = false;
    } catch (err) {
      connecting = false;
      error = `Could not save the server: ${errorOf(err).message}`;
    }
  }
</script>

<div class="setup" data-tauri-drag-region>
  <div class="column">
    <svg class="brand-icon" viewBox="0 0 1024 1024" aria-hidden="true">
      <defs>
        <linearGradient id="setupTi" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stop-color="#F0F1F5" />
          <stop offset="100%" stop-color="#B6BBC7" />
        </linearGradient>
        <linearGradient id="setupWh" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stop-color="#33353D" />
          <stop offset="100%" stop-color="#111216" />
        </linearGradient>
        <linearGradient id="setupCo" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stop-color="#3EA4FF" />
          <stop offset="50%" stop-color="#0A84FF" />
          <stop offset="100%" stop-color="#0052C2" />
        </linearGradient>
      </defs>
      <rect x="100" y="100" width="824" height="824" rx="190" fill="url(#setupTi)" />
      <circle cx="512" cy="512" r="310" fill="url(#setupWh)" />
      <circle cx="512" cy="512" r="115" fill="url(#setupCo)" />
    </svg>
    <h1>dapper</h1>
    <p class="tagline">Stream from Navidrome and sync music to your DAP</p>

    <form class="card" onsubmit={connect} novalidate>
      <h2>Connect to Navidrome</h2>

      {#if error}
        <ErrorBanner message={error} />
      {/if}

      <TextField
        bind:value={url}
        label="Server URL"
        placeholder="https://music.example.com"
        type="url"
        autocapitalize="off"
        error={errors.url}
      />
      <TextField bind:value={username} label="Username" autocapitalize="off" error={errors.username} />
      <SecretField bind:value={password} label="Password" error={errors.password} />

      <div class="connect">
        <Button type="submit" variant="primary" disabled={connecting}>
          {#if connecting}<Spinner size={16} />{:else}Connect{/if}
        </Button>
      </div>
    </form>

    <p class="footer">Lidarr and other options can be configured later in Settings.</p>
  </div>
</div>

<style>
  .setup {
    position: fixed;
    inset: 0;
    overflow: auto;
    display: flex;
    background:
      radial-gradient(circle at 50% 22%, rgba(10, 132, 255, 0.16), transparent 52%),
      var(--color-background);
    /* Clears the transparent macOS titlebar. */
    padding: 28px 32px 0;
  }
  .column {
    width: 400px;
    margin: auto;
    padding: 36px 0;
    display: flex;
    flex-direction: column;
    align-items: stretch;
  }
  .brand-icon {
    width: 72px;
    height: 72px;
    margin: 0 auto 12px;
    filter: drop-shadow(0 12px 24px rgba(0, 0, 0, 0.48));
  }
  h1 {
    margin: 0;
    text-align: center;
    font-size: 32px;
    font-weight: 700;
    letter-spacing: -1.2px;
  }
  .tagline {
    margin: 6px 0 28px;
    text-align: center;
    font-size: 13px;
    color: var(--color-text-secondary);
  }
  .card {
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 26px;
    background: rgba(30, 30, 35, 0.88);
    backdrop-filter: blur(24px);
    -webkit-backdrop-filter: blur(24px);
    border: 1px solid var(--color-glass-border);
    border-radius: 16px;
    box-shadow:
      0 24px 60px rgba(0, 0, 0, 0.48),
      inset 0 1px 0 var(--color-specular-top);
  }
  h2 {
    margin: 0 0 4px;
    font-size: 15px;
    font-weight: 600;
    letter-spacing: -0.2px;
  }
  .connect {
    display: flex;
    flex-direction: column;
    margin-top: 8px;
  }
  .connect :global(button) {
    height: 40px;
    font-size: 13.5px;
    font-weight: 600;
  }
  .connect :global(svg) {
    color: #fff;
  }
  .footer {
    margin: 18px 0 0;
    text-align: center;
    font-size: 11px;
    color: var(--color-text-tertiary);
  }
</style>
