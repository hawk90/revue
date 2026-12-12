#!/usr/bin/env python3
"""The stored form of the public API snapshot, and back (#1924).

Usage: public-api-format.py encode < RAW > SNAPSHOT
       public-api-format.py decode < SNAPSHOT > RAW
       public-api-format.py --self-test

`cargo public-api` prints one item per line with its full path, so a type's
path repeats on every method, and each type lists six or seven auto trait
impls. The snapshot stores the same lines in a shorter form that decodes back
to exactly what the tool printed:

- After an `impl` line, a member of the type it implements (`pub fn
  Type::name(..)`, `pub const Type::NAME`, `pub type Type::Output`) is
  indented by two spaces and written without `Type::`. So is a field or
  variant (`pub Type::name`) after its `pub struct`, `pub enum` or
  `pub union` line.
- The plain auto trait impls of one type (`impl core::marker::Send for Type`
  and the like, without generics) become one line:
  `auto Type: Send Sync !Unpin ...`, in the order the tool printed them.

The tool never prints a line that starts with a space or with `auto `, and
`encode` keeps a line as it is unless it decodes back to the same text, so
`decode(encode(raw)) == raw` always holds; `--self-test` and the snapshot
check both test it.
"""
import re
import sys

AUTO_TRAITS = {
    "Freeze": "core::marker::Freeze",
    "Send": "core::marker::Send",
    "Sync": "core::marker::Sync",
    "Unpin": "core::marker::Unpin",
    "UnsafeUnpin": "core::marker::UnsafeUnpin",
    "RefUnwindSafe": "core::panic::unwind_safe::RefUnwindSafe",
    "UnwindSafe": "core::panic::unwind_safe::UnwindSafe",
}
BY_PATH = {path: name for name, path in AUTO_TRAITS.items()}
AUTO_IMPL = re.compile(r"^impl (!?)(\S+) for (\S+)$")
AUTO_LINE = re.compile(r"^auto (\S+): (.+)$")
PATH = r"[A-Za-z_][A-Za-z0-9_]*(?:::[A-Za-z_][A-Za-z0-9_]*)*"
# The type an `impl` line is for: after ` for `, else after `impl` and its
# generics. A guess is enough: a member is shortened only when it decodes back.
IMPL_FOR = re.compile(r"^impl\b.*? for (" + PATH + ")")
IMPL_OF = re.compile(r"^impl(?:<.*?>)? (" + PATH + ")")
# A member line's keywords, before its path; a field or variant has none
MEMBER = re.compile(
    r'^(pub (?:(?:(?:unsafe|const|async|extern "[^"]*") )*(?:fn|const|type|static) )?)'
)
# A type whose fields or variants follow it
DEFINITION = re.compile(r"^pub (?:struct|enum|union) (" + PATH + ")$")
INDENT = "  "


def impl_target(line):
    """The type path whose members may follow `line`, or None"""
    if not line.startswith("impl"):
        m = DEFINITION.match(line)
        return m.group(1) if m else None
    m = IMPL_FOR.match(line) or IMPL_OF.match(line)
    return m.group(1) if m else None


def expand_member(line, target):
    """An indented member line with its type path put back"""
    m = MEMBER.match(line)
    if not m or target is None:
        return None
    return m.group(1) + target + "::" + line[m.end():]


def auto_impl(line):
    """(type, `!`-prefixed short trait name) of a plain auto trait impl"""
    m = AUTO_IMPL.match(line)
    if m and m.group(2) in BY_PATH:
        return m.group(3), m.group(1) + BY_PATH[m.group(2)]
    return None


def decode(lines):
    out = []
    target = None
    for line in lines:
        if line.startswith(INDENT):
            full = expand_member(line[len(INDENT):], target)
            if full is None:
                raise ValueError(f"an indented line outside an impl: {line!r}")
            out.append(full)
            continue
        m = AUTO_LINE.match(line)
        if m:
            ty = m.group(1)
            for name in m.group(2).split():
                neg = "!" if name.startswith("!") else ""
                out.append(f"impl {neg}{AUTO_TRAITS[name.lstrip('!')]} for {ty}")
            target = None
            continue
        out.append(line)
        target = impl_target(line)
    return out


def encode(lines):
    out = []
    target = None
    i = 0
    while i < len(lines):
        line = lines[i]
        auto = auto_impl(line)
        if auto:
            ty, names = auto[0], []
            while i < len(lines) and (a := auto_impl(lines[i])) and a[0] == ty:
                names.append(a[1])
                i += 1
            out.append(f"auto {ty}: {' '.join(names)}")
            target = None
            continue
        if target is not None:
            m = MEMBER.match(line)
            prefix = m.group(1) + target + "::" if m else None
            if prefix and line.startswith(prefix):
                short = m.group(1) + line[len(prefix):]
                if expand_member(short, target) == line:
                    out.append(INDENT + short)
                    i += 1
                    continue
        out.append(line)
        target = impl_target(line)
        i += 1
    return out


SELF_TEST = """\
pub struct revue::widget::Button
impl revue::widget::button::Button
pub fn revue::widget::button::Button::new(impl core::convert::Into<alloc::string::String>) -> Self
pub const fn revue::widget::button::Button::width(self, u16) -> Self
impl core::clone::Clone for revue::widget::button::Button
pub fn revue::widget::button::Button::clone(&self) -> Self
impl<T> core::ops::Deref for revue::widget::Wrap<T> where T: core::marker::Send
pub type revue::widget::Wrap<T>::Target = T
pub fn revue::widget::Wrap<T>::deref(&self) -> &T
impl core::iter::traits::iterator::Iterator for revue::widget::Iter
pub type revue::widget::Iter::Item = u8
pub const revue::widget::Iter::LIMIT: usize
pub fn revue::widget::other::Thing::not_this_type(&self)
impl core::marker::Freeze for revue::widget::button::Button
impl core::marker::Send for revue::widget::button::Button
impl !core::marker::Sync for revue::widget::button::Button
impl core::panic::unwind_safe::UnwindSafe for revue::widget::button::Button
impl core::marker::Send for revue::widget::Other
impl<T> core::marker::Send for revue::widget::Wrap<T> where T: core::marker::Send
pub fn revue::free(u8)
pub enum revue::widget::Kind
pub revue::widget::Kind::Plain
pub revue::widget::Kind::Sized(u16)
pub struct revue::widget::Point
pub revue::widget::Point::x: u16
pub revue::widget::button::Button::field: u16
""".splitlines()


def self_test():
    failures = []
    encoded = encode(SELF_TEST)
    if decode(encoded) != SELF_TEST:
        failures.append("the sample does not decode back to itself")
    want = {
        "  pub fn new(impl core::convert::Into<alloc::string::String>) -> Self": "a method",
        "  pub const fn width(self, u16) -> Self": "a const fn",
        "  pub fn clone(&self) -> Self": "a trait method",
        "  pub type Item = u8": "an associated type",
        "  pub const LIMIT: usize": "an associated const",
        "auto revue::widget::button::Button: Freeze Send !Sync UnwindSafe": "auto traits",
        "auto revue::widget::Other: Send": "one auto trait",
        "pub fn revue::widget::other::Thing::not_this_type(&self)": "another type's member",
        "impl<T> core::marker::Send for revue::widget::Wrap<T> where T: core::marker::Send": "a generic auto impl",
        "pub fn revue::free(u8)": "a free function",
        "  pub Plain": "a variant",
        "  pub Sized(u16)": "a variant with data",
        "  pub x: u16": "a field",
        "pub revue::widget::button::Button::field: u16": "another type's field",
    }
    for line, what in want.items():
        if line not in encoded:
            failures.append(f"{what}: missing {line!r}")
    # A path with generics is kept whole rather than guessed at
    if "pub fn revue::widget::Wrap<T>::deref(&self) -> &T" not in encoded:
        failures.append("a generic type's member was shortened")
    try:
        decode(["  pub fn stray(&self)"])
        failures.append("an indented line without an impl decoded")
    except ValueError:
        pass
    for f in failures:
        print("FAIL", f)
    print(f"{'FAILED' if failures else 'ok'}: encode/decode self-test")
    sys.exit(1 if failures else 0)


def main():
    if sys.argv[1:] == ["--self-test"]:
        self_test()
    if sys.argv[1:] not in (["encode"], ["decode"]):
        sys.exit(__doc__)
    lines = sys.stdin.read().splitlines()
    out = encode(lines) if sys.argv[1] == "encode" else decode(lines)
    if sys.argv[1] == "encode" and decode(out) != lines:
        sys.exit("error: the encoded snapshot does not decode back to the input")
    sys.stdout.write("\n".join(out) + ("\n" if out else ""))


if __name__ == "__main__":
    main()
