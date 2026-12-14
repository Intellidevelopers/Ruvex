import argparse

from greetings import greeting


def configure(parser: argparse.ArgumentParser) -> None:
    parser.add_argument("name", nargs="?", default="world")


def run(args: argparse.Namespace) -> None:
    print(greeting(args.name))
