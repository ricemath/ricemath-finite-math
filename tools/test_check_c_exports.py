"""Unit tests for the header reader of tools/check_c_exports.py (standard library only)."""

import importlib
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

check_c_exports = importlib.import_module("check_c_exports")


class DeclaredNamesTest(unittest.TestCase):
    """The header reader finds only file-level rm_ function declarations."""

    def names(self, text: str) -> set[str]:
        """Return the names the reader finds in text."""
        return check_c_exports.declared_names(text)

    def test_name_in_comment_is_not_a_declaration(self) -> None:
        """A name inside a block or line comment is ignored."""
        text = "/* rm_hidden(int x); */\n// rm_also_hidden(void);\nint rm_shown(int x);\n"
        assert self.names(text) == {"rm_shown"}

    def test_callback_parameter_is_not_a_declaration(self) -> None:
        """A callback parameter named rm_cb is not a declaration."""
        text = "void rm_run(void (*rm_cb)(int), int n);\n"
        assert self.names(text) == {"rm_run"}

    def test_declaration_on_three_lines(self) -> None:
        """A declaration split over three lines is read as one declaration."""
        text = "int32_t\nrm_split_over(\n    double x,\n    double *out);\n"
        assert self.names(text) == {"rm_split_over"}

    def test_macro_is_not_a_declaration(self) -> None:
        """Macros, including continued ones, are not declarations."""
        text = (
            "#define rm_macro(x) ((x) + 1)\n"
            "#define rm_multi(a, b) \\\n    ((a) + (b))\n"
            "int rm_real(int a);\n"
        )
        assert self.names(text) == {"rm_real"}

    def test_static_inline_function_is_not_a_declaration(self) -> None:
        """A static inline function with a body is not a declaration."""
        text = "static inline int rm_helper(int x) { return x + 1; }\nint rm_public(int x);\n"
        assert self.names(text) == {"rm_public"}

    def test_typedef_and_function_pointer_field_are_not_declarations(self) -> None:
        """A typedef and a struct field that is a function pointer are not declarations."""
        text = (
            "typedef int (*rm_callback)(int);\n"
            "struct rm_detail {\n    void (*rm_field)(int);\n    int rm_count;\n};\n"
            "int rm_after(int x);\n"
        )
        assert self.names(text) == {"rm_after"}

    def test_extern_c_block_declarations_are_read(self) -> None:
        """Declarations inside the C++ extern "C" guard are read."""
        text = (
            '#ifdef __cplusplus\nextern "C" {\n#endif\n'
            "int rm_inside(void);\n"
            "#ifdef __cplusplus\n}\n#endif\n"
        )
        assert self.names(text) == {"rm_inside"}

    def test_name_without_prefix_is_ignored(self) -> None:
        """A declaration whose name lacks the rm_ prefix is ignored."""
        text = "int other_fn(int x);\nint rm_kept(void);\n"
        assert self.names(text) == {"rm_kept"}


class MainExitCodeTest(unittest.TestCase):
    """The command line returns exit code 1 on a usage error."""

    def test_missing_arguments_exit_1(self) -> None:
        """Running with no library and no header returns 1."""
        assert check_c_exports.main(["check_c_exports.py"]) == 1


if __name__ == "__main__":
    unittest.main()
