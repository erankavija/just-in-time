# Deploying the JIT Server and Web UI

> **Diátaxis Type:** How-To Guide

JIT is CLI-first — most work is `jit` commands in a repository. This guide adds
the HTTP surface: the `jit-server` API and the web UI it serves.

The `jit-server` binary in the [published
archive](../../INSTALL.md#pre-built-binaries) already carries the built web UI,
so serving a repository needs no Node.js toolchain.

## Serving From an Installed `jit-server`

```bash
cd /path/to/your/repo
jit-server --data-dir .jit --bind 127.0.0.1:3000
```

Open `http://localhost:3000`: the API answers under `/api` and the embedded web
UI is served from `/` on the same origin.

`--web-dir` overrides the embedded assets with a built `dist/` directory, which
is how a source checkout serves a UI it just built:

```bash
jit-server --data-dir .jit --web-dir /path/to/just-in-time/web/dist --bind 127.0.0.1:3000
```

### Building the Web UI

A source checkout builds the bundle with the web workspace's own toolchain
(Node.js — see [optional
dependencies](../../INSTALL.md#optional-dependencies)):

```bash
cd web
npm install
npm run build   # produces dist/ with the static files
```

Compiling `jit-server` after this step embeds the bundle into the binary;
passing `dist/` to `--web-dir` serves it from the filesystem instead. Either
way the UI calls `/api` on its own origin, so a third option is any static
server that also proxies `/api` to `jit-server`.

`npm run dev` starts Vite for frontend asset work. This repository's Vite
configuration declares no `/api` proxy, so the dev server alone does not reach
a separately started `jit-server`: exercise the UI against JIT through one of
the arrangements above.

## Running as Background Services

### API Server With Systemd

```ini
# ~/.config/systemd/user/jit-server.service
[Unit]
Description=JIT API Server

[Service]
Type=simple
WorkingDirectory=/path/to/your/repo
ExecStart=/usr/local/bin/jit-server --data-dir .jit --bind 127.0.0.1:3000
Restart=on-failure

[Install]
WantedBy=default.target
```

```bash
systemctl --user daemon-reload
systemctl --user enable --now jit-server
```

### Web UI With Nginx

To serve the built assets from a separate web server, point it at `dist/` and
proxy the API to `jit-server`:

```nginx
server {
    listen 8080;
    root /path/to/just-in-time/web/dist;
    index index.html;

    # SPA routing
    location / {
        try_files $uri $uri/ /index.html;
    }

    # Proxy API requests
    location /api/ {
        proxy_pass http://127.0.0.1:3000;
    }
}
```

## Backup and Recovery

Back up a deployment by archiving the repository's `.jit/` directory, excluding
its `tmp/` scratch directory.

```bash
tar czf jit-backup-$(date +%Y%m%d).tar.gz --exclude=./tmp -C .jit .
```

`tmp/` can hold a mutation's redo record mid-flight, and carrying that record
into a restore would replay a mutation the restored repository never made.

Restore into a stopped deployment:

```bash
systemctl --user stop jit-server
tar xzf jit-backup-YYYYMMDD.tar.gz -C .jit
systemctl --user start jit-server
```

A data root restored this way carries no pending redo record, since the backup
excluded the scratch directory that would have held it.

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `JIT_DATA_DIR` | `./.jit` | `jit-server` data directory |
| `JIT_WORKTREE_ROOT` | derived | Code worktree root; overrides `[worktree].root` and resolves relative to the selected data root. See [Data and Worktree Roots](../reference/storage-format.md#data-and-worktree-roots) |
| `RUST_LOG` | `info` | Log level (trace, debug, info, warn, error) |
| `JIT_LOCK_TIMEOUT` | see description | Lock wait in whole seconds for every lock jit acquires (the default is the lock-acquisition timeout in [Runtime Defaults](../reference/runtime-defaults.md)) |

## Troubleshooting

### Service won't start

```bash
# Check logs
journalctl --user -u jit-server -f
```

### Health check failing

```bash
# Test API directly
curl -v http://localhost:3000/api/health

# Check if port is in use
ss -tlnp | grep 3000
```

### Data corruption

```bash
# Run recovery
jit recover

# Or validate
jit validate --fix
```

## See Also

- [Installation Guide](../../INSTALL.md) - Installing the CLI and the server
- [Multi-Agent Coordination](multi-agent-coordination.md) - Team workflows
- [Configuration](../reference/configuration.md) - Runtime options
