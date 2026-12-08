#### PREP ####

import argparse
import turtle
from .maze import Maze


def args_parsed() -> argparse.Namespace:

    parser = argparse.ArgumentParser(description="Better turtle maze-runner")
    parser.add_argument(
        "maze_nr",
        nargs="?",
        type=int,
        help="Which mazer to run (1-5)",
    )
    parser.add_argument(
        "-s",
        "--speed",
        type=int,
        default=0,
        help="Turtle speed (delay per action, lower=faster). Default=0",
    )
    args = parser.parse_args()
    args.maze_nr = args.maze_nr or int(input("Which maze you wanna run? [1-5]: "))
    if args.maze_nr > 5 or args.maze_nr < 1:
        raise SystemExit(101)
    return args


def maze_walker() -> None:
    args = args_parsed()
    m = Maze(args.maze_nr)
    t = turtle.Turtle(shape="turtle")
    t.color("#ff7200")

    turtle.Screen().delay(args.speed)

    # # start padda pos
    # print(f"pos t={pos(t)}")

    # padda goto entry
    t.penup()
    t.goto(m.entry())
    t.pendown()

    #### START ####
    import time

    time_start = time.time()

    while not m.at_exit(t.pos()):
        if not m.wall_at_left(t.heading(), t.pos()):
            t.left(90)
            t.forward(1)
        elif not m.wall_in_front(t.heading(), t.pos()):
            t.forward(1)
        else:
            t.right(90)

    time_end = time.time()

    print("done")
    print(time_end - time_start, "s")
    turtle.mainloop()
    exit
