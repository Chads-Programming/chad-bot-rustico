## Chad-bot rústico
Bot de la comunidad de [Discord](https://discord.gg/FSKeeDhMNN), hecho con [serenity](https://github.com/serenity-rs/serenity).

## Desarrollo

### Requisitos
- [rustup](https://rustup.rs): la versión de Rust se instala sola según [`rust-toolchain.toml`](./rust-toolchain.toml).
- Una base de datos PostgreSQL.

### Variables de entorno
Copia el archivo de ejemplo y completa los valores:

```bash
cp .env.example .env
```

| Variable | Requerida | Descripción |
| --- | --- | --- |
| `DISCORD_TOKEN` | Sí | Token del bot |
| `DISCORD_GUILD_ID` | Sí | ID del servidor de Discord |
| `DATABASE_URL` | Sí | URL de conexión a PostgreSQL |
| `API_KEY` | Sí | Clave que deben enviar los clientes HTTP en el header `Authorization` |
| `GITHUB_TOKEN` | Sí | Token para consultar los repositorios de la organización |
| `COIN_GECKO_API_KEY` | Sí | API key de CoinGecko |
| `PORT` | No | Puerto del servidor HTTP (`8000` por defecto) |
| `RUST_LOG` | No | Nivel de logs (`info` por defecto) |

### Ejecutar el bot

```bash
cargo run
```

### Antes de abrir un PR

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

## Producción

El bot se despliega en [Dokploy](https://dokploy.com) con cada push a `main`:

1. **CI** ([`checks.yaml`](./.github/workflows/checks.yaml)): formato, clippy y tests. También corre en cada PR.
2. **CD** ([`cd.yaml`](./.github/workflows/cd.yaml)): si el CI pasa, publica la imagen en `ghcr.io/chads-programming/chad-bot-rustico` y le pide a Dokploy que la despliegue.

### Configuración inicial

En Dokploy:

1. Crea una **Application** con el provider **Docker** y la imagen `ghcr.io/chads-programming/chad-bot-rustico:latest`. Si el paquete es privado, agrega las credenciales de `ghcr.io` (un token con `read:packages`).
2. Define las variables de entorno de la tabla anterior.
3. En **Domains**, apunta el dominio al puerto `8000`.
4. Deja **Autodeploy** apagado: el despliegue lo lanza el CD.
5. En **Settings → Deploy → Update config**, usa el orden **Stop first** para que no haya dos instancias del bot respondiendo a la vez.

En GitHub (**Settings → Secrets and variables → Actions**):

| Secret | Valor |
| --- | --- |
| `DOKPLOY_URL` | URL del panel, por ejemplo `https://dokploy.midominio.com` |
| `DOKPLOY_API_KEY` | API key generada en el perfil de Dokploy |
| `DOKPLOY_APPLICATION_ID` | ID de la aplicación |

### Volver a una versión anterior

Cada imagen también se publica con el tag `sha-<commit>`. Cambia el tag de la imagen en Dokploy y vuelve a desplegar.
