# pons

> [!IMPORTANT]
> **After two long days of active service, pons is retiring.** Turns out [luau-lsp 1.71.0](https://github.com/JohnnyMorganz/luau-lsp/releases/tag/1.71.0) had already fixed the problem before I shipped pons. In my defense, I was busy writing pons.
>
> In Roblox mode, luau-lsp now resolves `.luaurc` aliases that point to `@game` paths through your project's sourcemap.
>
> Enable Roblox mode in your editor, keep your rogen sourcemap up to date, and map aliases directly in `.luaurc`. For example, set `"shared": "@game/ReplicatedStorage/Shared"` under `"aliases"` to use `require("@shared/Greeter/Greeting")` without running the pons watcher.

**pons** brings full compatibility between **larvae** and **rogen** by enabling filesystem-based aliases in a few steps.

## Install

Using either `rokit`:

```sh
rokit add post-ill/pons
```

or `embr`:

```sh
embr tool add post-ill/pons
embr install
```

## Configure

### pons

Run `pons` once to generate `pons.json`.

```sh
pons
```

Match the instance paths in `pons.json` to your **rogen** routes.
Set `rogen` to the executable name on your PATH or its full path.
Each `$path` is relative to `pons/`.

```json
{
    "name": "pons",
    "rogen": "rogen",
    "tree": {
        "$className": "DataModel",
        "ReplicatedStorage": {
            "Shared": {
                "$path": "src/Shared"
            }
        },
        "StarterPlayer": {
            "StarterPlayerScripts": {
                "Client": {
                    "$path": "src/Client"
                }
            }
        },
        "ServerScriptService": {
            "Server": {
                "$path": "src/Server"
            }
        }
    }
}
```

### larvae

pons generates a rojo-like structure inside `pons/src`. Point `input` to that directory.

```toml
input = "pons/src"
```

Define your aliases in `larvae.toml`.

```toml
[aliases]
shared = "@game/ReplicatedStorage/Shared"
server = "@game/ServerScriptService/Server"
# and so on...
```

Finally, point **larvae** to the generated rojo project.

```toml
[rojo]
project = "pons/pons.project.json"
```

### Sync and watch

Run `pons` once more to start watching for changes.

- Run `larvae self sync-luaurc` without alias inversion errors.
- Every change inside `src/` automatically updates `pons/src/`.
- Run `larvae process` as usual.
- Enjoy!

### Packages

If your project uses dependencies outside `src/`, use the same Roblox instance paths in `pons.json` as in your `*.rogen.json`.

For example, this rogen configuration maps the `Packages/` folder in your project root to `ReplicatedStorage/pkg`.

```json
{
    "name": "project",
    "sourcePaths": ["src"],
    "routes": {
        "server": "ServerScriptService/Server",
        "client": "StarterPlayer/StarterPlayerScripts/Client",
        "shared": "ReplicatedStorage/Shared",
        "*": "ReplicatedStorage/Shared"
    },
    "tree": {
        "$className": "DataModel",
        "ReplicatedStorage": {
            // Here
            "pkg": {
                "$path": "Packages/"
            }
        }
    }
}
```

In `pons.json`, keep `pkg` under `ReplicatedStorage` and change its `$path` to `../Packages/`.

The generated project file lives at `pons/pons.project.json`, so relative paths start inside `pons/`. The `../` moves up one level to your project root, where `Packages/` lives.

```json
{
    "name": "pons",
    "rogen": "rogen",
    "tree": {
        "$className": "DataModel",
        "ReplicatedStorage": {
            "Shared": {
                "$path": "src/Shared"
            },
            // Here
            "pkg": {
                "$path": "../Packages/"
            }
        },
        ...
    }
}
```

The Roblox instance path stays the same, so you can keep your existing alias in `larvae.toml`.

```toml
[aliases]
pkg = "@game/ReplicatedStorage/pkg"
```

## Issues

Feel free to open an [issue](https://github.com/post-ill/pons/issues) if you find a bug or want a feature you'd like to see!
