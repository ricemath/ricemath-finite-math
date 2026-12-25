#!/usr/bin/env python3
"""Unit tests for the header reader of tools/check_c_exports.py (standard library only)."""

import importlib
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

check_c_exports = importlib.import_module("check_c_exports")


class DeclaredNamesTest(unittest.TestCase):
    def names(self, text):
        return check_c_exports.declared_names(text)

    def test_name_in_comment_is_not_a_declaration(self):
        text = "/* rm_hidden(int x); */\n// rm_also_hidden(void);\nint rm_shown(int x);\n"
        self.assertEqual(self.names(text), {"rm_shown"})

    def test_callback_parameter_is_not_a_declaration(self):
        text = "void rm_run(void (*rm_cb)(int), int n);\n"
        self.assertEqual(self.names(text), {"rm_run"})

    def test_declaration_on_three_lines(self):
        text = "int32_t\nrm_split_over(\n    double x,\n    double *out);\n"
        self.assertEqual(self.names(text), {"rm_split_over"})

    def test_macro_is_not_a_declaration(self):
        text = "#define rm_macro(x) ((x) + 1)\n#define rm_multi(a, b) \\\n    ((a) + (b))\nint rm_real(int a);\n"
        self.assertEqual(self.names(text), {"rm_real"})

    def test_static_inline_function_is_not_a_declaration(self):
        text = "static inline int rm_helper(int x) { return x + 1; }\nint rm_public(int x);\n"
        self.assertEqual(self.names(text), {"rm_public"})

    def test_typedef_and_function_pointer_field_are_not_declarations(self):
        text = (
            "typedef int (*rm_callback)(int);\n"
            "struct rm_detail {\n    void (*rm_field)(int);\n    int rm_count;\n};\n"
            "int rm_after(int x);\n"
        )
        self.assertEqual(self.names(text), {"rm_after"})

    def test_extern_c_block_declarations_are_read(self):
        text = '#ifdef __cplusplus\nextern "C" {\n#endif\nint rm_inside(void);\n#ifdef __cplusplus\n}\n#endif\n'
        self.assertEqual(self.names(text), {"rm_inside"})

    def test_name_without_prefix_is_ignored(self):
        text = "int other_fn(int x);\nint rm_kept(void);\n"
        self.assertEqual(self.names(text), {"rm_kept"})


class MainExitCodeTest(unittest.TestCase):
    def test_missing_arguments_exit_1(self):
        self.assertEqual(check_c_exports.main(["check_c_exports.py"]), 1)


if __name__ == "__main__":
    unittest.main()
