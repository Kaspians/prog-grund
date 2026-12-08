import time


def lab01():
    import lab01 as lab

    lab.main()


def lab02():
    import lab02 as lab

    # lab.main()
    torun = input("Lab to run [a|b|c] ")
    match torun:
        case "a":
            lab.pattern()
        case "b":
            lab.two_paddor()
        case "c":
            lab.turtle_walk()


def lab03():
    import lab03 as lab

    lab.main()
