import argparse
import sys

from commands import COMMANDS
from greetings import greeting


def main() -> None:
    args = sys.argv[1:]
    if args and args[0] in COMMANDS:
        parser = argparse.ArgumentParser(description="{{ project_name }}")
        subcommands = parser.add_subparsers(dest="command", required=True)
        for name, module in COMMANDS.items():
            module.configure(subcommands.add_parser(name))
        options = parser.parse_args(args)
        COMMANDS[options.command].run(options)
        return

    parser = argparse.ArgumentParser(
        description="{{ project_name }}",
        epilog="Commands: " + ", ".join(COMMANDS),
    )
    parser.add_argument("name", nargs="?", default="world")
    print(greeting(parser.parse_args(args).name))


if __name__ == "__main__":
    main()
