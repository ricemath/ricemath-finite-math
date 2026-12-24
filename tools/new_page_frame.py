"""Print the Languages line or the footer of a user page (languages or footer)."""

import importlib
import sys


def main() -> None:
    """Print the requested text of tools/check_pages.py."""
    sys.path.insert(0, "tools")
    pages = importlib.import_module("check_pages")
    print(pages.LANGUAGES_LINE if sys.argv[1] == "languages" else pages.FOOTER)


if __name__ == "__main__":
    main()
