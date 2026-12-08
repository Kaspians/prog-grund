#!/bin/python3
# pattern.py

# 2
#
def pattern() -> None:
    import turtle

    foobar = turtle.Turtle()
    for _ in range(9):
        foobar.forward(50)
        foobar.left(140)
        foobar.forward(50)
        foobar.right(100)

    turtle.mainloop()
