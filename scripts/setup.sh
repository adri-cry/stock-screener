#!/bin/bash
set -e

echo "=== Stock Screener Setup ==="

if [ -f /etc/os-release ]; then
    . /etc/os-release
    OS=$ID
elif [[ "$OSTYPE" == "darwin"* ]]; then
    OS="macos"
else
    echo "OS tidak dikenali"
    exit 1
fi

echo "Detected OS: $OS"

install_postgres() {
    if command -v psql &> /dev/null; then
        echo "PostgreSQL sudah terinstall: $(psql --version)"
        return
    fi
    echo "Installing PostgreSQL..."
    if [ "$OS" = "ubuntu" ] || [ "$OS" = "debian" ]; then
        sudo apt-get update
        sudo apt-get install -y postgresql postgresql-contrib
        sudo systemctl enable postgresql
        sudo systemctl start postgresql
    elif [ "$OS" = "macos" ]; then
        brew install postgresql@16
        brew services start postgresql@16
    fi
}

setup_database() {
    echo "Setting up database..."
    if [ "$OS" = "ubuntu" ] || [ "$OS" = "debian" ]; then
        sudo -u postgres psql -c "CREATE USER screener WITH PASSWORD 'screener123';" 2>/dev/null || true
        sudo -u postgres psql -c "CREATE DATABASE screener_db OWNER screener;" 2>/dev/null || true
        sudo -u postgres psql -c "GRANT ALL PRIVILEGES ON DATABASE screener_db TO screener;" 2>/dev/null || true
    elif [ "$OS" = "macos" ]; then
        psql postgres -c "CREATE USER screener WITH PASSWORD 'screener123';" 2>/dev/null || true
        psql postgres -c "CREATE DATABASE screener_db OWNER screener;" 2>/dev/null || true
    fi
    echo "Database screener_db siap"
}

install_rust() {
    if command -v cargo &> /dev/null; then
        echo "Rust sudah terinstall: $(cargo --version)"
        return
    fi
    echo "Installing Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
}

install_sqlx_cli() {
    if command -v sqlx &> /dev/null; then
        echo "sqlx-cli sudah terinstall"
        return
    fi
    echo "Installing sqlx-cli..."
    cargo install sqlx-cli --no-default-features --features rustls,postgres
}

install_cargo_watch() {
    if command -v cargo-watch &> /dev/null; then
        return
    fi
    echo "Installing cargo-watch..."
    cargo install cargo-watch
}

install_ollama() {
    if command -v ollama &> /dev/null; then
        echo "Ollama sudah terinstall: $(ollama --version)"
        return
    fi
    echo "Installing Ollama..."
    curl -fsSL https://ollama.ai/install.sh | sh
}

install_node() {
    if command -v node &> /dev/null; then
        echo "Node.js sudah terinstall: $(node --version)"
        return
    fi
    echo "Installing Node.js via nvm..."
    curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.39.0/install.sh | bash
    export NVM_DIR="$HOME/.nvm"
    [ -s "$NVM_DIR/nvm.sh" ] && . "$NVM_DIR/nvm.sh"
    nvm install 20
    nvm use 20
}

setup_env() {
    if [ ! -f .env ]; then
        cp .env.example .env
        echo ".env dibuat dari .env.example"
    else
        echo ".env sudah ada"
    fi
}

setup_frontend() {
    echo "Installing frontend dependencies..."
    cd frontend && npm install && cd ..
}

install_postgres
setup_database
install_rust
install_sqlx_cli
install_cargo_watch
install_ollama
install_node
setup_env
setup_frontend

echo ""
echo "=== Setup selesai! ==="
echo "1. Edit .env sesuai konfigurasi lokal"
echo "2. make migrate"
echo "3. make pull-model"
echo "4. make start"
