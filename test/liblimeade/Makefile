#!/usr/bin/make
# quick-in-dirty test runners

LIB_DIR ?= ../../liblimeade
INCLUDE_DIR ?= $(LIB_DIR)/include
LIB_RPATH := $(abspath $(LIB_DIR))

test1:
	gcc -I$(INCLUDE_DIR) test1.c -L$(LIB_DIR) -Wl,-rpath,'$(LIB_RPATH)' -l:liblimeade-0.1.so -lz -o test1.out
	valgrind --leak-check=full ./test1.out

test2:
	gcc -I$(INCLUDE_DIR) test2.c -L$(LIB_DIR) -Wl,-rpath,'$(LIB_RPATH)' -l:liblimeade-0.1.so -lz -o test2.out
	valgrind --leak-check=full ./test2.out

test3_graph:
	python3 -m venv .env
	./.env/bin/pip install pandas matplotlib
	./.env/bin/python3 test_visualizer.py test3.csv

test4_graph:
	./.env/bin/python3 test_visualizer.py test4.csv

test3:
	gcc -I$(INCLUDE_DIR) test3.c -L$(LIB_DIR) -Wl,-rpath,'$(LIB_RPATH)' -l:liblimeade-0.1.so -lz -o test3.out -O2
	./test3.out
	#-@cat test3.csv
	$(MAKE) test3_graph

test4:
	gcc -I$(INCLUDE_DIR) test4.c -L$(LIB_DIR) -Wl,-rpath,'$(LIB_RPATH)' -l:liblimeade-0.1.so -lz -o test4.out -O2
	./test4.out
	#-@cat test4.csv
	$(MAKE) test4_graph

test5:
	gcc -I$(INCLUDE_DIR) test_ack_concurrency.c -L$(LIB_DIR) \
	  -Wl,-rpath,'$(LIB_RPATH)' -l:liblimeade-0.1.so -lz -pthread \
	  -o test_ack_concurrency.out
	./test_ack_concurrency.out

clean:
	-@rm test*.out *.csv *.txt *.png *.svg

all: test1 test2 test3 test4 test5
