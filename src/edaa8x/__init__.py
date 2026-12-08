from .labs import *


# TODO: argparse -> choose labXX and its args
def main() -> None:
    lab = str(input("Which lab do you want to run (01-10) "))
    lab = f"lab{lab:0>2}"  ##Also work: lab.zfill(3) : format(int("5"), "03d")

    globals()[lab]()
