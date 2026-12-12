import argparse

from greetings import greeting


def main() -> None:
    parser = argparse.ArgumentParser(description="{{ project_name }}")
    parser.add_argument("name", nargs="?", default="world")
    print(greeting(parser.parse_args().name))

if __name__ == "__main__":
    main()
