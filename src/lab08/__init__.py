#!/usr/bin/env python3

from .board import TicTacToeBoard
from .window_tk import TicTacToeApp


# NOTE: [x] upg6 - __name__ == __main__
def main() -> None:
    """
    `Main()` run until board `is_full`
    - `<xy>`(int)        => `place()`
    - `h`elp(string)     => `print(help)`
    - `p`rint(string)    => `print_board()`
    - `q`uit(string)     => `break`
    - `r`estart(string)  => `restart()`

    .. code-block:: markdown
    **markdown** like this, _btw_
    """
    t = TicTacToeBoard()
    t.print_board(False)
    turn = 0

    gui_or_cli = input("<g>ui or <c>li? ")
    if gui_or_cli == "g":
        tk = TicTacToeApp(t)
        while tk:
            input()  # why was this required for running GUI ??

    elif gui_or_cli == "c":
        help = f"""
What do you want to do? Type:
- <xy>(int)          => `place()`
- `h`elp(string)     => `print(help)`
- `p`rint(string)    => `print_board()`
- `q`uit(string)     => `break`
- `r`estart(string)  => `restart()`
            """
        print(help)
        while not t.is_full():
            print()
            print(f"Marker's turn: > {t.marker} <")
            ask = input("action(xy|'h'|'p'|'q'|'r'): ")
            if len(ask) == 2:
                row, col = ask[0], ask[1]
                if row in ("0", "1", "2") and col in ("0", "1", "2"):
                    wasPlaced = t.place(t.marker, int(row), int(col))
                    t.print_board(False)
                    if t.is_winner(t.marker):
                        print(f"\033[32m{t.marker} WIN\033[0m")
                        break
                    elif wasPlaced:
                        t.marker = "O" if t.marker == "X" else "X"
                        turn += 1
                else:
                    print("\n    0 <= int <= 2")

            elif ask == "h":
                print(help)
            elif ask == "p":
                t.print_board(False)
            elif ask == "q":
                break
            elif ask == "r":
                t.restart()
                t.print_board(False)
            else:
                print(
                    '\n\t\033[33mOnly [xy](2-char-int, repressenting coordinates),\n\t"q"(uit), or "r"(estart)\033[0m'
                )

            t.is_full()
            print("is_full() =", t.is_full())
    else:
        print("\033[33m[UNKNOWN] What? Try again...\033[0m")
