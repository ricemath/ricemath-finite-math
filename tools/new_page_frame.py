"""Print the Languages line and the footer of a user page (Usage: new_page_frame.py languages|footer)."""

import sys

sys.path.insert(0, "tools")
import check_pages as c  # noqa: E402

print(c.LANGUAGES_LINE if sys.argv[1] == "languages" else c.FOOTER)
