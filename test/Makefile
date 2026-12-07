
# TODO this system sucks.

ROOT_DIR := $(abspath ..)

.PHONY: all liblimeade receiver clean

all: liblimeade receiver

liblimeade:
	$(MAKE) -C $(ROOT_DIR)/liblimeade so
	$(MAKE) -C $(ROOT_DIR)/test/liblimeade all LIB_DIR=$(ROOT_DIR)/liblimeade

receiver:
	cargo test --manifest-path $(ROOT_DIR)/receiver/Cargo.toml

clean:
	$(MAKE) -C $(ROOT_DIR)/liblimeade clean
	cargo clean --manifest-path $(ROOT_DIR)/receiver/Cargo.toml
