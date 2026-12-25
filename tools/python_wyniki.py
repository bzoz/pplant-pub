#!/usr/bin/env python3
"""Zapisuje, co te same programy robia w prawdziwym Pythonie. Test w tests/program.rs porownuje z tym jezyk z gry.

python tools/python_wyniki.py                    tworzy tests/python.json (300 losowych programow)
python tools/python_wyniki.py 20000 7 plik.json  wieksza proba z innym ziarnem, do sprawdzenia przez PROGRAMY=plik.json
"""
import ast
import contextlib
import io
import json
import random
import sys
import traceback

OWN = [
    "print(7 // 2, -7 // 2, 7 // -2, -7 % 3, 7 % -3, -7.5 // 2, -7.5 % 2, 7.5 % -2)",
    "print(0.0 * -1, -0.0, 0.0 % -3, -0.0 // 5, 5.0 % 5, -5.0 % 5, 1 / -1e400)",
    "print(1e16, 1e15, 123456789012345678.0, 1e-5, 0.0001, 1.5e300, 1e22, 1e23, 0.1 + 0.2, 100.0, 5e-324)",
    "print(2001599834386887.25, 1286742786025260.25, 0.3, 2.5, 5e-5)",
    "print(round(2.5), round(3.5), round(-2.5), round(2.675, 2), round(0.5, 0), round(1e300, 2), round(7, 3), round(-0.04, 1))",
    "print(int(-3.9), int(3.9), float(3), int(True), abs(-4), abs(-4.5), abs(True), -True, +True)",
    "print(True + 1, True == 1, False < 0.5, 1 == 1.0, 'a' == 1, None == None, None != 0)",
    "print(2 ** 10, 2 ** -1, -2 ** 2, 2 ** 3 ** 2, (-8) ** 2, 2 ** 62, 0 ** 0, 0.5 ** 2)",
    "print(9007199254740993 == 9007199254740992.0, 9007199254740993 > 9007199254740992.0, 2 ** 53 + 1.0)",
    "print(1 < 2 < 3, 1 < 3 < 2, 3 > 2 == 2, 1 < 2 > 1 != 5, not 1 == 2, not not 3)",
    "print(0 or 'a', '' or 0, 3 and 4, 0 and 4, None or False, 1 and '' or 2.5)",
    "print('ab' * 3, 3 * 'x', 'a' * -1, 'a' * True, 'moc' + ' ' + 'pary', 'a' < 'b', 'ab' < 'a', 'żółw' > 'zebra')",
    "print(min(1, 1.0), min(1.0, 1), max(1, True), max(2, 7, 3), min('b', 'a'), min(3, -0.5))",
    "print()\nprint('a\\tb\\\\c', \"it's\", 'dwie\\nlinie')\nprint(None, True, 1.0)",
    "x = 5\nx += 2\nx -= 1\nx *= 3\nx /= 4\nprint(x)\nx //= 2\nprint(x)\nx **= 3\nx %= 5\nprint(x)",
    "def f(n):\n    if n < 2:\n        return n\n    return f(n - 1) + f(n - 2)\nprint(f(12))",
    "suma = 0\ndef dodaj(x):\n    global suma\n    suma = suma + x\nfor i in range(10):\n    dodaj(i)\nprint(suma, i)",
    "for i in range(3):\n    for j in range(5, 0, -2):\n        if j == 3:\n            continue\n        if i == 2:\n            break\n        print(i, j)\nprint(i, j)",
    "for i in range(3):\n    i = i * 10\n    print(i)\nfor i in range(5, 5):\n    print('nic')\nprint(i)",
    "n = 0\nwhile True:\n    n = n + 1\n    if n % 2: continue\n    if n > 7: break\n    print(n)\nprint('koniec', n)",
    "def f(x):\n    for i in range(1, 10):\n        while x > 0:\n            x = x - i\n            if x < 5: return i * 100 + x\nprint(f(30), f(-1))",
    "def f(): pass\nprint(f(), f() is None, 3 is not None)",
    "if 0:\n    print(1)\nelif '':\n    print(2)\nelif 0.0: print(3)\nelse:\n    print(4)",
    "a = (1 +\n     2) * (\n  3)\nprint(a,\n      a)\nb = 1; c = 2; print(b, c);",
    "def abs(x):\n    return 'moje'\nprint(abs(-1))\nmin = 3\nprint(min + 1)",
    "def f(a, b,):\n    a = a + b\n    return a\na = 100\nprint(f(1, 2,), a)",
    "x = 3\ndef f():\n    print(x)\n    x = 4\nf()",
    "print(x)\nx = 1",
    "x = 1\nprint(x / 0)",
    "x = 1.5\nif x:\n    print(x % 0)",
    "print('a' + 1)",
    "print(-'a')",
    "for i in range(1.5): pass",
    "for i in range(1, 5, 0): pass",
    "def f(a): return a\nprint(f(1))\nprint(f(1, 2))",
    "x = 5\nprint('przed')\nx()",
    "print(None < 1)",
    "x = 10.0\nfor i in range(400):\n    x = x * 10\nprint(x, x - x, x > 1, -x)\nprint(int(x))",
    "print(round(1e400 - 1e400))",
    "print(1e200 ** 2)",
    "ą = 1\nżółw_2 = ą + 1\nprint(żółw_2)",
    "if True:\n\tprint(1)\n\tif True:\n\t\tprint(2)\nprint(3)",
    "x = 1\n\n    # wciety komentarz\nprint(x)  # koniec\n\n",
    "f = max\nprint(f(1, 2))",
    "i = 7\nfor i in range(2): pass\nprint(i)\nprint(.5, 5., 1.e2, 1E-3)",
]


class Losy:
    """Losowe programy: maja sie roznic dzialaniami i sterowaniem, a nie byc madre."""

    def __init__(self, seed, wild):
        self.r, self.wild = random.Random(seed), wild

    def number(self):
        r = self.r
        return r.choice([str(r.randrange(0, 10)), str(r.randrange(0, 1000)), f"{r.randrange(0, 80) / 8}", f"{r.random() * 100:.3f}", "0", "1", "0.5", "1e6", "True"] + (["1e-7", "3e18", "9007199254740993", "1e200"] if self.wild else []))

    def value(self, deep=0):
        r = self.r
        k = r.randrange(0, 20 if deep < 3 else 6)
        if k < 3:
            return self.number()
        if k < 6:
            return r.choice(self.names)
        v = lambda: self.value(deep + 1)
        if k < 12:
            return f"{v()} {r.choice(['+', '-', '*'])} {v()}" if r.random() < 0.6 else f"{v()} {r.choice(['/', '//', '%'])} {v() if r.random() < 0.1 else r.choice(['2', '-3', '0.75', '7', '-1.5'])}"
        if k == 12:
            return f"({v()})"
        if k == 13:
            return f"-{v()}"
        if k == 14:
            return f"{r.choice(['min', 'max'])}({v()}, {v()})"
        if k == 15:
            return f"{r.choice(['abs', 'round', 'int', 'float'])}({v()})"
        if k == 16:
            return f"round({v()}, {r.randrange(0, 5)})"
        if k == 17:
            return f"{r.choice(['f', 'g'])}({v()})" if self.names[0] != "p" else v()
        if k == 18:
            return f"{r.choice(self.names)} ** {r.choice(['2', '3', '0'] + (['-1', '0.5', '-2', '1.5'] if self.wild else []))}" if self.wild else f"{r.randrange(-5, 9)} ** {r.randrange(0, 6)}"
        if r.random() < 0.08:
            return r.choice(["'a'", "'zaba'", "''", "None", "'x y' * 2"])
        return self.test(deep + 1)

    def test(self, deep=0):
        r = self.r
        k = r.randrange(0, 8)
        v = lambda: self.value(deep + 1)
        if k < 5 or deep > 3:
            return f"{v()} {r.choice(['<', '<=', '>', '>=', '==', '!='])} {v()}"
        if k == 5:
            return f"not {self.test(deep + 1)}"
        if k == 6:
            return f"{v()} {r.choice(['<', '==', '>='])} {v()} {r.choice(['<', '!=', '>'])} {v()}"
        return f"{self.test(deep + 1)} {r.choice(['and', 'or'])} {self.test(deep + 1)}"

    def block(self, tab, deep, loop):
        for _ in range(self.r.randrange(1, 4)):
            self.line(tab, deep, loop)

    def line(self, tab, deep, loop):
        r, add = self.r, lambda t: self.out.append("    " * tab + t)
        k = r.randrange(0, 14 if deep < 3 else 7)
        if k < 4:
            add(f"{r.choice(self.names)} = {self.value()}")
        elif k == 4:
            add(f"{r.choice(self.names)} {r.choice(['+=', '-=', '*='])} {self.value()}")
        elif k < 7:
            add(f"print({', '.join(self.value() for _ in range(r.randrange(1, 4)))})")
        elif k < 10:
            add(f"if {self.test()}:")
            self.block(tab + 1, deep + 1, loop)
            if r.random() < 0.4:
                add(f"elif {self.value()}:")
                self.block(tab + 1, deep + 1, loop)
            if r.random() < 0.5:
                add("else:")
                self.block(tab + 1, deep + 1, loop)
        elif k < 12:
            add(f"for {r.choice(self.names)} in range({r.choice(['4', '1, 6', '9, 0, -3', '-3, 4, 2', '2, 2'])}):")
            self.block(tab + 1, deep + 1, True)
        elif loop:
            add(f"if {self.test()}: {r.choice(['break', 'continue'])}")
        else:
            n = f"n{len(self.out)}"
            add(f"{n} = 0")
            add(f"while {n} < {r.randrange(1, 6)} and ({self.test()}):")
            self.out.append("    " * (tab + 1) + f"{n} += 1")
            self.block(tab + 1, deep + 1, True)

    def program(self):
        self.out = []
        for name in "fg":
            self.names = ["p", "a", "z"]
            self.out.append(f"def {name}(p):")
            if self.r.random() < 0.5:
                self.out.append("    global z")
            self.out.append(f"    a = {self.number()}")
            self.block(1, 1, False)
            self.out.append(f"    return {self.value()}")
        self.names = list("abcz")
        for n in self.names:
            self.out.append(f"{n} = {self.number()}")
        for _ in range(self.r.randrange(3, 7)):
            self.line(0, 0, False)
        self.out.append("print(a, b, c, z)")
        return "\n".join(self.out)


class Dosc(BaseException):
    pass


def calm(op, a, b):
    """Mnozenie i potega. Gra konczy na 64 bitach i 1000 znakow, a Python liczylby dalej coraz wieksze wartosci."""
    whole = isinstance(a, int) and isinstance(b, int)
    if op == "**":
        if whole and abs(a) > 1 and b > 64:
            raise Dosc
        c = a ** b
    else:
        if any(isinstance(x, str) and isinstance(y, int) and len(x) * y > 1000 for x, y in ((a, b), (b, a))):
            raise Dosc
        c = a * b
    if whole and abs(c) > 2**64 or isinstance(c, complex):
        raise Dosc
    return c


class Calm(ast.NodeTransformer):
    SIGNS = {ast.Mult: "*", ast.Pow: "**"}

    def call(self, node, a, b):
        c = ast.Call(ast.Name("calm", ast.Load()), [ast.Constant(self.SIGNS[type(node.op)]), a, b], [])
        return ast.fix_missing_locations(ast.copy_location(c, node))

    def visit_BinOp(self, node):
        self.generic_visit(node)
        return self.call(node, node.left, node.right) if type(node.op) in self.SIGNS else node

    def visit_AugAssign(self, node):
        self.generic_visit(node)
        if type(node.op) not in self.SIGNS:
            return node
        old = ast.copy_location(ast.Name(node.target.id, ast.Load()), node)
        return ast.copy_location(ast.Assign([node.target], self.call(node, old, node.value)), node)


def play(text):
    """Co program wypisal i w ktorej linii stanal (0: doszedl do konca)."""
    out, line = io.StringIO(), 0
    try:
        with contextlib.redirect_stdout(out):
            tree = Calm().visit(ast.parse(text, "<p>"))
            exec(compile(tree, "<p>", "exec"), {"calm": calm})
    except Dosc:
        return None
    except SyntaxError as e:
        line = e.lineno
    except Exception as e:
        line = [f.lineno for f in traceback.extract_tb(e.__traceback__) if f.filename == "<p>"][-1]
    return {"program": text, "out": out.getvalue(), "line": line}


def main():
    many, seed = (int(sys.argv[1]), int(sys.argv[2])) if len(sys.argv) > 2 else (300, 1)
    path = sys.argv[3] if len(sys.argv) > 3 else "tests/python.json"
    r = Losy(seed, len(sys.argv) > 3)
    all_ = [play(t) for t in OWN]
    good = bad = 0
    # Wiekszosc losowych programow staje na bledzie, wiec zostaje ich tylko trzecia czesc.
    while good + bad < many:
        p = play(r.program())
        if p and len(p["program"]) < 1100 and len(p["out"]) < 500 and (not p["line"] or bad * 2 <= good):
            good, bad = good + (not p["line"]), bad + (p["line"] > 0)
            all_.append(p)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("[\n" + ",\n".join(json.dumps(p, ensure_ascii=False) for p in all_) + "\n]\n")
    print(len(all_), "programow, z bledem", sum(p["line"] > 0 for p in all_))


if __name__ == "__main__":
    main()
