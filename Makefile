.PHONY: setup migrate backend frontend start stop-pg start-pg pull-model start-ollama test build

setup:
	@bash scripts/setup.sh

migrate:
	@bash scripts/migrate.sh

backend:
	@bash scripts/start-backend.sh

frontend:
	@bash scripts/start-frontend.sh

start-pg:
	@sudo systemctl start postgresql || brew services start postgresql@16

stop-pg:
	@sudo systemctl stop postgresql || brew services stop postgresql@16

pull-model:
	@ollama pull gemma4

start-ollama:
	@ollama serve &
	@echo "Ollama jalan di http://localhost:11434"

start:
	@if command -v tmux &> /dev/null; then \
		tmux new-session -d -s screener -n ollama 'ollama serve'; \
		tmux new-window -t screener -n backend 'bash scripts/start-backend.sh'; \
		tmux new-window -t screener -n frontend 'bash scripts/start-frontend.sh'; \
		tmux attach -t screener; \
	else \
		echo "Install tmux atau jalankan manual:"; \
		echo "  Terminal 1: ollama serve"; \
		echo "  Terminal 2: make backend"; \
		echo "  Terminal 3: make frontend"; \
	fi

test:
	@cd backend && cargo test --workspace

build:
	@cd backend && cargo build --release
	@cd frontend && npm run build
