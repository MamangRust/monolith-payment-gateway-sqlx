#!/usr/bin/env bash

# =========================================================================
# LOCAL MICROSERVICES RUNNER SCRIPT
# =========================================================================
# This script compiles and starts all Rust services locally, linking them
# to their respective ports and isolated Redis caching ports.
#
# Press Ctrl+C at any time to gracefully shut down all background processes.

set -e

# Define services with their respective host REDIS_PORT mapping
# Format: "package_name:redis_port"
SERVICES=(
  "auth:6380"
  "user:6381"
  "role:6384"
  "card:6382"
  "merchant:6383"
  "saldo:6385"
  "topup:6387"
  "transaction:6386"
  "transfer:6388"
  "withdraw:6389"
  "apigateway:6379"
)

export SQLX_OFFLINE=true

# Colors for pretty terminal output
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

echo -e "${BLUE}=========================================================================${NC}"
echo -e "${BLUE}           🚀 STARTING PAYMENT GATEWAY SYSTEM LOCALLY                   ${NC}"
echo -e "${BLUE}=========================================================================${NC}"

# 1. Create logs directory
LOG_DIR="./logs/local"
mkdir -p "$LOG_DIR"
echo -e "${GREEN}✓${NC} Redirecting service logs to ${CYAN}${LOG_DIR}/*.log${NC}"

# 2. Check if Docker infrastructure is running
if ! docker compose ps | grep -q "Up"; then
  echo -e "${YELLOW}⚠️  Warning: It looks like Docker infrastructure is not running.${NC}"
  echo -e "   Please run 'docker compose up -d' first to start Databases & Caches."
  echo ""
  read -p "Do you want to continue anyway? (y/N) " -n 1 -r
  echo ""
  if [[ ! $REPLY =~ ^[Yy]$ ]]; then
    exit 1
  fi
fi

# 3. Compile genproto first (essential Protobuf bindings)
echo -e "\n${BLUE}[1/2] Compiling Protobuf contract bindings...${NC}"
cargo build -p genproto

# 4. Compile all crates
echo -e "\n${BLUE}[2/2] Compiling all workspace packages...${NC}"
cargo build --workspace --bins

# Array to keep track of running process IDs (PIDs)
declare -A PIDS

# Cleanup function to kill all background services on Ctrl+C
cleanup() {
  echo -e "\n\n${YELLOW}🛑 Shutting down all background services gracefully...${NC}"
  for service_info in "${SERVICES[@]}"; do
    IFS=":" read -r name rport <<< "$service_info"
    pid=${PIDS[$name]}
    if [ -n "$pid" ] && kill -0 "$pid" 2>/dev/null; then
      echo -e "Stopping ${CYAN}${name}-service${NC} (PID: $pid)..."
      kill "$pid" 2>/dev/null || kill -9 "$pid" 2>/dev/null
    fi
  done
  echo -e "${GREEN}✓ All services stopped successfully.${NC}"
  exit 0
}

# Register the cleanup trap
trap cleanup SIGINT SIGTERM EXIT

# 5. Start each service in the background
echo -e "\n${BLUE}=========================================================================${NC}"
echo -e "${BLUE}           🔥 LAUNCHING DOMAIN & API GATEWAY SERVICES                    ${NC}"
echo -e "${BLUE}=========================================================================${NC}"

for service_info in "${SERVICES[@]}"; do
  IFS=":" read -r name rport <<< "$service_info"
  
  log_file="${LOG_DIR}/${name}.log"
  echo -n -e "Starting ${CYAN}${name}-service${NC} (Redis Port: ${YELLOW}${rport}${NC})... "
  
  # Run the compiled binary directly in the background with inline env and log redirection
  # Redirect both stdout and stderr to the specific service log file
  REDIS_PORT=$rport "./target/debug/${name}" > "$log_file" 2>&1 &
  
  pid=$!
  PIDS[$name]=$pid
  echo -e "${GREEN}SUCCESS (PID: ${pid})${NC}"
  sleep 0.5 # Small delay to sequence the startup logs nicely
done

echo -e "${BLUE}=========================================================================${NC}"
echo -e "${GREEN}✨ ALL SERVICES RUNNING LOCALLY DIRECTLY ON YOUR HOST MACHINE!${NC}"
echo -e "${YELLOW}ℹ️  Press Ctrl+C to terminate all services at once.${NC}"
echo -e "   Check service logs by running: ${CYAN}tail -f ${LOG_DIR}/<service-name>.log${NC}"
echo -e "${BLUE}=========================================================================${NC}"

# Keep the script active and monitor child processes
while true; do
  for service_info in "${SERVICES[@]}"; do
    IFS=":" read -r name rport <<< "$service_info"
    pid=${PIDS[$name]}
    if ! kill -0 "$pid" 2>/dev/null; then
      echo -e "${RED}❌ Error: ${name}-service (PID: $pid) has crashed or exited!${NC}"
      echo -e "   Inspect the logs for details: ${CYAN}tail -n 20 ${LOG_DIR}/${name}.log${NC}"
      # Remove from array to avoid repeated alert
      unset PIDS[$name]
    fi
  done
  sleep 3
done
