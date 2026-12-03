import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { useEffect, useRef, useState, type KeyboardEvent } from 'react';
import { createRoot } from 'react-dom/client';
import logo from '../src-tauri/icons/64x64.png';

const hostsRequest = invoke<string[]>('load_hosts').then(
  (hosts) => ({ hosts, error: '' }),
  (error: unknown) => ({ hosts: null, error: String(error) }),
);

function App() {
  const [{ hosts, error: loadError }, setHosts] = useState<Awaited<typeof hostsRequest>>({
    hosts: null,
    error: '',
  });
  const [query, setQuery] = useState('');
  const [selected, setSelected] = useState(0);
  const [actionError, setActionError] = useState('');
  const search = useRef<HTMLInputElement>(null);
  const results = useRef<HTMLDivElement>(null);
  const filter = query.toLowerCase();
  const matches = hosts?.filter((host) => host.toLowerCase().includes(filter)) ?? [];
  const activeHost = matches[selected];

  useEffect(() => {
    void hostsRequest.then(setHosts);
  }, []);

  function filterHosts(value: string) {
    setQuery(value);
    setSelected(0);
    setActionError('');
    results.current?.scrollTo(0, 0);
  }

  async function connect(host: string) {
    setActionError('');
    try {
      await invoke('connect_host', { host });
    } catch (error) {
      setActionError(String(error));
    }
  }

  function handleSearchKey(event: KeyboardEvent<HTMLInputElement>) {
    if (event.nativeEvent.isComposing || event.altKey || event.ctrlKey || event.metaKey) return;

    switch (event.key) {
      case 'ArrowUp':
      case 'ArrowDown': {
        event.preventDefault();
        if (matches.length) {
          const step = event.key === 'ArrowDown' ? 1 : -1;
          const next = Math.max(0, Math.min(selected + step, matches.length - 1));
          setSelected(next);
          document.getElementById(`host-${next}`)?.scrollIntoView({ block: 'nearest' });
        }
        break;
      }
      case 'Enter':
        event.preventDefault();
        if (activeHost && !event.repeat) void connect(activeHost);
        break;
      case 'Delete':
        event.preventDefault();
        filterHosts('');
        break;
    }
  }

  return (
    <main
      className="flex h-dvh flex-col"
      onKeyDown={(event) => {
        if (event.key === 'Escape' && !event.nativeEvent.isComposing) {
          event.preventDefault();
          void getCurrentWindow().close().catch((error: unknown) => setActionError(String(error)));
        }
      }}
    >
      <header className="flex shrink-0 flex-col gap-3 px-4 pt-4 pb-3">
        <div className="flex items-center gap-2.5">
          <img className="size-7" src={logo} alt="" draggable="false" />
          <h1 className="text-xl font-semibold tracking-tight">SSH hosts</h1>
        </div>
        <div className="search-field flex items-center gap-2 rounded-md px-2.5">
          <span className="search-icon size-3.5 shrink-0" aria-hidden="true" />
          <input
            ref={search}
            autoFocus
            role="combobox"
            aria-label="Filter hosts"
            aria-expanded={matches.length > 0}
            aria-controls="host-list"
            aria-autocomplete="list"
            aria-activedescendant={activeHost ? `host-${selected}` : undefined}
            autoComplete="off"
            spellCheck={false}
            placeholder="Filter hosts…"
            value={query}
            onChange={(event) => filterHosts(event.target.value)}
            onKeyDown={handleSearchKey}
            className="min-w-0 flex-1 py-2 outline-none"
          />
          {query && (
            <button
              type="button"
              aria-label="Clear filter"
              className="clear-filter size-6 rounded text-lg leading-none"
              onClick={() => {
                filterHosts('');
                search.current?.focus();
              }}
            >
              ×
            </button>
          )}
        </div>
      </header>

      <div ref={results} className="min-h-0 flex-1 overflow-y-auto px-4">
        <ul id="host-list" role="listbox" aria-label="SSH hosts" hidden={!matches.length}>
          {matches.map((host, index) => (
            <li
              key={host}
              id={`host-${index}`}
              role="option"
              aria-selected={index === selected}
              className="host-row flex cursor-pointer items-center justify-between gap-2 rounded-md px-2.5 py-2"
              title={host}
              onMouseEnter={() => setSelected(index)}
              onMouseDown={(event) => event.preventDefault()}
              onClick={() => {
                search.current?.focus();
                void connect(host);
              }}
            >
              <span className="truncate font-mono">{host}</span>
              <span className="host-arrow" aria-hidden="true">↗</span>
            </li>
          ))}
        </ul>
        {loadError ? (
          <p role="alert" className="error py-2">{loadError}</p>
        ) : !hosts ? (
          <p role="status" className="startup-status py-2">Loading hosts…</p>
        ) : !matches.length && (
          <p role="status" className="muted py-2">
            {hosts.length ? 'No matching hosts.' : (
              <>Add a <code>Host</code> alias to <code>~/.ssh/config</code>, then reopen VerySSH.</>
            )}
          </p>
        )}
      </div>

      {actionError && <p role="alert" className="error px-4 py-2">{actionError}</p>}
      <footer className="muted flex shrink-0 flex-wrap items-center justify-between gap-x-3 gap-y-1 px-4 py-2.5 text-xs">
        <span>{hosts && (query ? `${matches.length} of ${hosts.length}` : `${hosts.length} ${hosts.length === 1 ? 'host' : 'hosts'}`)}</span>
        <div className="flex gap-2.5">
          <span><kbd>↑↓</kbd> Select</span>
          <span><kbd>↵</kbd> Connect</span>
        </div>
      </footer>
    </main>
  );
}

createRoot(document.getElementById('root')!).render(<App />);
