install:
	cargo build --release
	sudo cp target/release/bakir-shield /usr/local/bin/
	sudo chmod +x /usr/local/bin/bakir-shield
	@echo "✅ تم تنصيب Bakir-Shield بنجاح! جرب: sudo bakir-shield -status"

uninstall:
	sudo rm /usr/local/bin/bakir-shield
	@echo "🛑 تم حذف البرنامج من النظام."