.PHONY: help linux macos windows clean

help:
	@echo "⭐ Project-lens Release Builder ⭐"
	@echo ""
	@echo "Available commands:"
	@echo "  make buildin-linux    Build for Linux"
	@echo "  make buildin-macos    Build for macOS"
	@echo "  make buildin-windows  Build for Windows"
	@echo "  make clean            Remove build and Python environments"
	@echo ""
	@echo "  Make sure you have rust and cargo installed       "

buildin-linux:
	@printf '%s\n' \
	'                  _           _        _                ' \
	'  _ __  _ __ ___ (_) ___  ___| |_     | | ___ _ __  ___ ' \
	" | '_ \| '__/ _ \| |/ _ \/ __| __|____| |/ _ \ '_ \/ __|" \
	' | |_) | | | (_) | |  __/ (__| ||_____| |  __/ | | \__ \' \
	' | .__/|_|  \___// |\___|\___|\__|    |_|\___|_| |_|___/' \
	' |_|           |__/'

	@echo "⭐ Building Project-lens for Linux..."

	python3 -m venv .venv
	.venv/bin/python -m pip install --upgrade pip
	.venv/bin/python -m pip install -r requirements.txt
	cargo build --release

	@echo "⭐ Finished build for linux"

buildin-macos:
	@printf '%s\n' \
	'                  _           _        _                ' \
	'  _ __  _ __ ___ (_) ___  ___| |_     | | ___ _ __  ___ ' \
	" | '_ \| '__/ _ \| |/ _ \/ __| __|____| |/ _ \ '_ \/ __|" \
	' | |_) | | | (_) | |  __/ (__| ||_____| |  __/ | | \__ \' \
	' | .__/|_|  \___// |\___|\___|\__|    |_|\___|_| |_|___/' \
	' |_|           |__/'

	@echo "⭐ Building Project-lens for MacOS..."

	python3 -m venv .venv
	.venv/bin/python -m pip install --upgrade pip
	.venv/bin/python -m pip install -r requirements.txt
	cargo build --release

	@echo "⭐ Finished build for MacOS"

buildin-windows:
	@printf '%s\n' \
	'                  _           _        _                ' \
	'  _ __  _ __ ___ (_) ___  ___| |_     | | ___ _ __  ___ ' \
	" | '_ \| '__/ _ \| |/ _ \/ __| __|____| |/ _ \ '_ \/ __|" \
	' | |_) | | | (_) | |  __/ (__| ||_____| |  __/ | | \__ \' \
	' | .__/|_|  \___// |\___|\___|\__|    |_|\___|_| |_|___/' \
	' |_|           |__/'

	@echo "⭐ Building Project-lens for Windows..."

	python -m venv .venv
	.venv\Scripts\python.exe -m pip install --upgrade pip
	.venv\Scripts\python.exe -m pip install -r requirements.txt
	cargo build --release

	@echo "⭐ Finished build for Windows"

clean:
	cargo clean
	rm -rf .venv
