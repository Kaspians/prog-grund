#!/usr/bin/env python3

import sys


def c_printf(arr: tuple):
    sys.stdout.write("".join(arr))


str_larp = ("I", "'", "m", " ", "a", " ", "c", "-", "s", "t", "r", "\n", "\0")
c_printf(str_larp)
