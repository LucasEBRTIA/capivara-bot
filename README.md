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

## Deploy Gratuito no Hugging Face Spaces (Sem Cartão)

1. Acesse [huggingface.co/new-space](https://huggingface.co/new-space).
2. Escolha um nome (ex.: `capivara-bot`), selecione **Docker** → **Blank** e clique em **Create Space**.
3. No repositório do Space, conecte ou envie os arquivos do seu GitHub (`https://github.com/LucasEBRTIA/capivara-bot`) — o `Dockerfile` já está configurado na porta `7860` e compila frontend + backend automaticamente.

---

## Deploy Gratuito na Oracle Cloud (Always Free)

1. Crie uma VM **Always Free** (Ubuntu 22.04/24.04 — `VM.Standard.A1.Flex` ARM ou `VM.Standard.E2.1.Micro`).
2. No painel da Oracle Cloud (**VCN → Security List → Ingress Rules**), libere a porta TCP **80** (origem `0.0.0.0/0`).
3. Conecte via SSH na VM, instale o Docker e suba o projeto:

```bash
sudo apt-get update && sudo apt-get install -y git docker.io docker-compose-v2
sudo iptables -I INPUT 6 -m state --state NEW -p tcp --dport 80 -j ACCEPT
sudo netfilter-persistent save || true

git clone https://github.com/LucasEBRTIA/capivara-bot.git
cd capivara-bot
sudo docker compose up -d --build
```

O banco `capivara_public.db` e os `snapshots/` ficarão salvos permanentemente na pasta `./data` do disco da VM.

### Backup Automático para o Google Drive (Opcional)

O `bot-server` gera snapshots consistentes do SQLite a cada 50 partidas e a cada 6 horas em `./data/snapshots`. Para enviá-los automaticamente para o seu **Google Drive**:

1. No seu PC (que tem navegador), instale o [rclone](https://rclone.org/downloads/) e execute `rclone config`:
   - Escolha **New remote** → nome: `gdrive` → tipo: **Google Drive** (`drive`) → faça login na sua conta Google.
2. Copie o arquivo `rclone.conf` gerado (em `~/.config/rclone/rclone.conf` ou `%APPDATA%\rclone\rclone.conf`) para `./rclone/rclone.conf` na VM da Oracle Cloud.
3. Suba com o perfil de backup ativado:

```bash
sudo docker compose --profile backup up -d --build
```

A cada 6 horas o container `capivara-bot-backup` enviará os novos snapshots para a pasta `capivara-bot-backups` no seu Google Drive.


