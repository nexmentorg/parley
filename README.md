<div style="text-align: left;">
	<img src="./assets/parley.png" width="300"  >
</div>

# Parley (beta)

**A FOSS, local-first API client for developers.**

Parley lets you describe API requests as plain text files, run them from your terminal, and check the responses against what you expect. Your requests, environments and secrets stay on your machine, and everything lives in files you can commit alongside your code.

- **Plain-text requests**: one readable file per request, easy to review in a diff
- **Environments and variables**: the same request against local, staging or production
- **Assertions**: check status, headers, body fields and response time
- **Request chaining**: capture values from one response and use them in the next
- **Flows**: run a sequence of requests in order
- **Imports**: bring in curl commands, OpenAPI specs, and Postman, Bruno or Insomnia collections
- **Built for CI and scripts**: JSON and JUnit output, meaningful exit codes
- **Built for AI agents**: an MCP server and structured JSON results, so an agent can run your requests and read the outcome

## Install

### Using Cargo (Rust Users)

```sh
cargo install parley-api-cli
```

### Using Scripts

```sh
curl -fsSL https://install.nexment.org/parley.sh | bash
```

```sh
irm https://install.nexment.org/parley.ps1 | iex
```

Pre-built binaries are available on the [GitHub releases page](https://github.com/nexmentorg/parley/releases).

This installs a single binary named `parley`.

## Quick start

Send a one-off request:

```sh
parley inspect http://localhost:3000/health
```

Create a project and run it:

```sh
parley init
parley run --env local
```

## Commands

| Command              | Description                                           |
| -------------------- | ----------------------------------------------------- |
| `parley inspect`     | Send a one-off request, no files needed               |
| `parley run`         | Run a request, a folder of requests, or a flow        |
| `parley init`        | Create a new Parley project                           |
| `parley new`         | Create a new request file                             |
| `parley import`      | Import from curl, OpenAPI, Postman, Bruno or Insomnia |
| `parley export`      | Export a request as curl                              |
| `parley watch`       | Re-run requests when files change                     |
| `parley mcp`         | Start the MCP server for AI agents                    |
| `parley completions` | Generate shell completions                            |

Run `parley --help` or `parley <command> --help` for details.

## Documentation

Full documentation is at [nexment.org/parley/docs](https://nexment.org/parley/docs).

## Reporting issues

Found a bug or have feedback? Open an issue on [GitHub](https://github.com/nexmentorg/parley/issues) or email [contact@nexment.org](mailto:contact@nexment.org).

To report a security vulnerability, see [SECURITY.md](./SECURITY.md).

## Contributing

Parley is in active early development and is not accepting code contributions at this time. See [CONTRIBUTING.md](./CONTRIBUTING.md).

## License

This project **Parley** is licensed under **Apache License 2.0**.

Copyright (C) 2026 Nexment <contact@nexment.org>

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.

See full text file here : [LICENSE](./LICENSE)

---

This project is developed under **Nexment**.

Visit : [nexment.org](https://nexment.org)
