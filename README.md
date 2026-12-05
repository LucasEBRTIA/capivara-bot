# Capivara Bot

Motor de xadrez que **nasce zerado** (sem conhecimento prévio de valor de peças ou aberturas) e aprende continuamente jogando contra humanos, contra si mesmo e contra outras engines UCI.

O repositório reúne a restauração do protótipo original em **Java (2019)** e a arquitetura definitiva em **Rust (Cargo Workspace)** + **React/TypeScript (`chessground`)**, compartilhando o mesmo núcleo entre CLI/UCI, aplicativo Desktop (**Tauri v2**) e servidor Web público (**Axum + WebSockets**).

---

## Estrutura do Repositório

```text
├── Bot-Java/               # Protótipo original em Java restaurado + TesteFase1
├── crates/
│   ├── chess-core/         # Árbitro de regras via shakmaty, Zobrist u64, perft e tripla repetição
│   ├── bot-engine/         # IA híbrida (UCB1 + PST TD-Learning + aprendizado espelhado) e SQLite WAL
│   ├── bot-cli/            # Executável UCI + arena de treino/benchmark no terminal
│   └── bot-server/         # Servidor Axum + WebSockets + proteção anti-trollagem e snapshots
├── packages/
│   └── chess-ui/           # Componentes React compartilhados (chessground + setas Raio-X)
└── apps/
    ├── desktop/            # Aplicativo Desktop (Tauri v2 + React/TS)
    └── web/                # Interface Web pública (React/TS + Vite)
```

---

## Como a IA Aprende

1. **Camada 1 — Memória Tabular (`DashMap` + UCB1):** indexa cada posição por hash **Zobrist `u64`**, armazenando visitas (`N`) e soma de recompensas (`W`) para equilibrar exploração de lances inéditos e aproveitamento dos melhores caminhos ($\bar{Q} = W / N$).
2. **Camada 2 — Generalização Incremental (`PstModel`):** tabela peça-casa (`6 × 64`) inicializada em **`0.0`** e ajustada por descida de gradiente ($\tanh$) ao fim de cada partida, permitindo avaliar posições inéditas de meio-jogo.
3. **Aprendizado Espelhado e Desconto Temporal:** ao fim de cada partida, todos os lances (do bot e do adversário) recebem retorno descontado ($\gamma = 0.93$) na perspectiva de quem moveu, fazendo o bot aprender também com as vitórias dos oponentes.
4. **Persistência Rápida:** gravação em lote no **SQLite em modo WAL** via `sqlx` (`state_stats`, `model_weights` e `games_history`).

---

## Como Executar

### 1. Testes Automatizados
```powershell
# Rust (chess-core, bot-engine, bot-cli, bot-server e capivara-desktop)
cargo test --workspace

# Protótipo Java restaurado
javac -encoding UTF-8 Bot-Java/*.java
java -cp Bot-Java TesteFase1
```

### 2. CLI (UCI, Treino e Benchmark)
```powershell
# Treinar em auto-jogo
cargo run --release -p bot-cli -- train --games 500 --db capivara.db

# Avaliar contra jogador aleatório
cargo run --release -p bot-cli -- bench --games 200 --db capivara.db

# Modo UCI (para interfaces como Arena / Cutechess / En Croissant)
cargo run --release -p bot-cli -- --db capivara.db
```

### 3. Aplicativo Desktop (Tauri v2)
```powershell
npm install
npm --workspace @capivara/desktop run tauri dev
```
Inclui modos **Humano vs Bot**, **Bot vs Bot** (ao vivo ou contra engine UCI externa), **Treino Headless** em paralelo, **Histórico & Replay** e painel **Raio-X da IA**.

### 4. Site Público (Axum + WebSockets)
```powershell
npm install
npm --workspace @capivara/web run build
cargo run --release -p bot-server
```
Acesse `http://localhost:8080`. Variáveis opcionais de ambiente: `CAPIVARA_PORT` (`8080`), `CAPIVARA_DB` (`capivara_public.db`), `CAPIVARA_SNAPSHOTS` (`snapshots`) e `CAPIVARA_WEB_DIST` (`apps/web/dist`).

---

## Deploy com Docker (PaaS ou VPS)

O repositório já inclui [Dockerfile](Dockerfile) e [docker-compose.yml](docker-compose.yml) prontos para compilar o frontend (`apps/web/dist`) e o servidor (`bot-server`):

- **Plataformas PaaS (Render, Railway, Koyeb, etc.):** conecte o repositório do GitHub usando o runtime **Docker**. O servidor lê automaticamente a variável `PORT` injetada pela plataforma (ou `CAPIVARA_PORT`, padrão `7860` no container).
- **Persistência Gratuita na Nuvem (`DATABASE_URL`):** caso a plataforma tenha disco efêmero (como o plano grátis do Render), crie um banco gratuito no **[Neon PostgreSQL](https://neon.tech)** (sem cartão) e adicione a variável **`DATABASE_URL`** com a *Connection String* do Neon nas configurações do serviço — o `bot-server` cria as tabelas automaticamente e passa a salvar tudo no Postgres.
- **Servidor Linux / VPS com Docker Compose:**

```bash
git clone https://github.com/LucasEBRTIA/capivara-bot.git
cd capivara-bot
docker compose up -d --build
```

O banco `capivara_public.db` e os `snapshots/` ficam salvos no volume `./data:/data`.

### Backup Automático para o Google Drive (Opcional)

O `bot-server` gera snapshots consistentes do SQLite em `/data/snapshots` (`capivara_latest.db` e `capivara_snap_*.db`). Você pode ativar o backup/restauração automática de duas formas:

1. No seu computador, instale o [rclone](https://rclone.org/downloads/) e execute `rclone config`:
   - Crie um remote chamado `gdrive` do tipo **Google Drive** (`drive`) e faça login.
2. **Em PaaS (Render, Railway, etc.):** codifique o `rclone.conf` em Base64 e adicione como variável de ambiente **`RCLONE_CONF_B64`** no painel do serviço (o container restaura `capivara_latest.db` ao iniciar e envia novos snapshots a cada 30 min):
   ```powershell
   # PowerShell (Windows) para copiar o Base64 do rclone.conf
   [Convert]::ToBase64String([IO.File]::ReadAllBytes("$env:APPDATA\rclone\rclone.conf"))
   ```
3. **Em VPS com Docker Compose:** copie o `rclone.conf` para `./rclone/rclone.conf` e suba com:
   ```bash
   docker compose --profile backup up -d --build
   ```


