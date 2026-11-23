NAME := Gomoku
CARGO ?= cargo
SRC := $(wildcard src/*.rs)
CARGO_LOCK := $(wildcard Cargo.lock)

.PHONY: all clean fclean re

all: $(NAME)

$(NAME): Cargo.toml $(CARGO_LOCK) $(SRC)
	$(CARGO) build --release
	cp target/release/gomoku $(NAME)

clean:
	$(CARGO) clean

fclean: clean
	rm -f $(NAME)

re: fclean all
