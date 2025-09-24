install:
	cargo build --release
	sudo install -m755 target/release/hikana /usr/bin/hikana

uninstall:
	sudo rm -f /usr/bin/hikana

clean:
	cargo clean
