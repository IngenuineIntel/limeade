.PHONY: build

build:
	$(MAKE) -C liblimeade
	$(MAKE) -C client
	$(MAKE) -C receiver

test:
	$(MAKE) -C test

install:
	$(MAKE) -C liblimeade install
	$(MAKE) -C client install
	$(MAKE) -C receiver install

clean:
	$(MAKE) -C liblimeade clean
	$(MAKE) -C client clean
	$(MAKE) -C receiver clean
	$(MAKE) -C test clean
