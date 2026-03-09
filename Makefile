# Makefile لـ Bakir-Opt - أداة الصيانة السيادية
BINARY_NAME=bakir-opt
INSTALL_PATH=/usr/local/bin

# الأمر الافتراضي: بناء البرنامج فقط
all: build

build:
	cargo build --release

# أمر التنصيب: ينقل الملف للمسار السيادي ويعطيه الصلاحيات
install: build
	sudo cp target/release/$(BINARY_NAME) $(INSTALL_PATH)/
	sudo chmod +x $(INSTALL_PATH)/$(BINARY_NAME)
	@echo "✅ تم تنصيب Bakir-Opt بنجاح! جرب الآن: sudo bakir-opt"

# أمر الحذف: لتنظيف النظام إذا أردت
uninstall:
	sudo rm $(INSTALL_PATH)/$(BINARY_NAME)
	@echo "🗑️ تم إزالة الأداة من النظام بنجاح."