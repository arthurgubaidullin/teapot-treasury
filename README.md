# Teapot Treasury

![Static Badge](https://img.shields.io/badge/status-project?label=experimental)
[![Open in Dev Containers](https://img.shields.io/static/v1?label=Dev%20Containers&message=Open&color=blue)](https://vscode.dev/redirect?url=vscode://ms-vscode-remote.remote-containers/cloneInVolume?url=https://github.com/arthurgubaidullin/teapot-treasury)

If you already have VS Code and Docker installed, you can click the badge above or [here](https://vscode.dev/redirect?url=vscode://ms-vscode-remote.remote-containers/cloneInVolume?url=https://github.com/arthurgubaidullin/teapot-treasury) to get started. Clicking these links will cause VS Code to automatically install the Dev Containers extension if needed, clone the source code into a container volume, and spin up a dev container for use.

**Status**: Experimental — for learning and testing purposes only.

## Usage

### Quickstart

```shell
git clone https://github.com/arthurgubaidullin/teapot-treasury.git

cd teapot-treasury

docker compose up -d

curl 127.0.0.1:3000 | jq
```

### API Endpoints

#### POST /donations

Records a new donation.

Request Headers:

```
Content-Type: application/json
```

Request Body:

```json
{
  "id": "test",
  "from_person": "loki",
  "amount": 9000
}
```

Response status code:

```json
201
```

#### POST /expenses

Records a new expense.

Request Headers:

```
Content-Type: application/json
```

Request Body:

```json
{
  "id": "test",
  "amount": 100
}
```

Response status code:

```json
201
```

#### GET /treasury

Retrieves the balance of treasury.

Response:

```json
{
  "balance": 8900
}
```

## License

Copyright (c) Artur Gubaidullin. All rights reserved.

Licensed under the [MIT](LICENSE) license.

## Contribution

Unless you explicitly state otherwise, any Contribution intentionally submitted for inclusion in the work by you, as defined in the [MIT](LICENSE) license, shall be licensed as above, without any additional terms or conditions.
