
NAME := myapp
PROJDIR := .

SRCS := main.cpp
LIBS := -L../sudachi-capi/target/release -lsudachi_capi -Wl,-rpath,'$$ORIGIN/../sudachi-capi/target/release'

CC := gcc
CXX := g++
LD := $(CXX)
INCLUDEPATH := -I.
CFLAGS := -O3 $(INCLUDEPATH)
CXXFLAGS := -O3 $(INCLUDEPATH)

OBJS := $(SRCS:%.c=%.o)
OBJS := $(OBJS:%.cpp=%.o)
OBJS := $(OBJS:%.cc=%.o)
DEPS := $(SRCS:%.c=%.d)
DEPS := $(DEPS:%.cpp=%.d)
DEPS := $(DEPS:%.cc=%.d)

all: build-rust-lib $(NAME)

.PHONY: build-rust-lib
build-rust-lib:
	cargo build --offline --release --manifest-path ../sudachi-capi/Cargo.toml

$(NAME): $(OBJS) Makefile
	$(LD) $(OBJS) -o $(NAME) $(LIBS)

.c.o:
	$(CC) $(CFLAGS) -MMD -MP -MF $(<:%.c=%.d) -c $< -o $(<:%.c=%.o)

.cc.o:
	$(CXX) $(CXXFLAGS) -MMD -MP -MF $(<:%.cc=%.d) -c $< -o $(<:%.cc=%.o)

.cpp.o:
	$(CXX) $(CXXFLAGS) -MMD -MP -MF $(<:%.cpp=%.d) -c $< -o $(<:%.cpp=%.o)

.PHONY: clean
clean:
	-rm $(NAME)
	find $(PROJDIR) -name "*.o" -exec rm {} \;
	find $(PROJDIR) -name "*.d" -exec rm {} \;

.PHONY: run
run: all
	cd .. && echo 吾輩は猫である | ./cpp/$(NAME)

.PHONY: install
install:
	install -m 755 $(NAME) ~/.local/bin/

.PHONY: uninstall
uninstall:
	rm ~/.local/bin/$(NAME)

-include $(DEPS)
