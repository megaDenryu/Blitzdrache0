"""裁定待ちの語の Markdown の表を、同じ場所の CSV へ移す。

`_doc/計画/ユビキタス言語/<区切られたドメイン>/裁定待ちの語/` の下の `.md` を全部読み、表の行だけを取り出して、
同じ名前の `.csv` に書く。表の外の文(定義の文・「出典の節」の見出しなど)は捨てる。
`- 語: …` の箇条書きで書いた語も、表の有る無しにかかわらず行として取る(`- 語:` が1行の始まり)。

呼び出し側との約束:
- 引数: `[--書く]`。付けないときは読んで数えるだけで、ファイルを変えない。付けると `.csv` を書き、元の `.md` を消す
- 作業ディレクトリ: リポジトリのルート
- 標準出力: ファイルの数・表の数・行の数と、読めなかった行(ファイルと行番号と理由)
- 終了コード: 0 は全部読めた。1 は読めない行があった(`--書く` でも、そのときはファイルを1つも変えない)。2 は引数の誤り
- 書く CSV の列: 語・区切られたドメイン・暫定の定義・使っている場所・既存語で表せないと考えた理由・旧名・Gemini のチェック・Gemini の改名案。
  見出しの「旧称」は「旧名」に、「暫定の定義(改訂の案)」は「暫定の定義」に読み替える。
  「区切られたドメイン」の列の無い表は、フォルダーの1段目(区切られたドメインのフォルダー)の名前で埋める。
  元の表に無い列は空の欄にする。文字コードは UTF-8、改行は CRLF

検査していないこと: 欄の中身(語が本当に語か・定義が定義文か)は見ない。見るのは表の形だけである。
"""

from __future__ import annotations

import csv
import sys
from dataclasses import dataclass
from pathlib import Path

ユビキタス言語のフォルダー = Path("_doc/計画/ユビキタス言語")
CSVの列 = (
    "語",
    "区切られたドメイン",
    "暫定の定義",
    "使っている場所",
    "既存語で表せないと考えた理由",
    "旧名",
    "Gemini のチェック",
    "Gemini の改名案",
)
見出しの読み替え = {"旧称": "旧名", "暫定の定義(改訂の案)": "暫定の定義"}


@dataclass(frozen=True)
class 読めない行:
    ファイル: Path
    行番号: int
    理由: str


@dataclass(frozen=True)
class 語の行:
    欄: dict[str, str]


@dataclass(frozen=True)
class ファイルの読み取り結果:
    ファイル: Path
    表の数: int
    行list: list[語の行]
    読めない行list: list[読めない行]


def 欄に分ける(行: str) -> list[str]:
    """`| a | b |` の形の1行を欄に分ける。`\\|` は欄の区切りでなく文字の `|` として残す。"""
    中身 = 行.strip()[1:-1] if 行.strip().endswith("|") else 行.strip()[1:]
    欄list: list[str] = []
    いまの欄 = ""
    i = 0
    while i < len(中身):
        if 中身[i] == "\\" and i + 1 < len(中身) and 中身[i + 1] == "|":
            いまの欄 += "|"
            i += 2
            continue
        if 中身[i] == "|":
            欄list.append(いまの欄.strip())
            いまの欄 = ""
        else:
            いまの欄 += 中身[i]
        i += 1
    欄list.append(いまの欄.strip())
    return 欄list


def 見出しを列名にする(見出しlist: list[str]) -> list[str] | None:
    """見出しの欄を CSV の列名へ読み替える。知らない見出しが1つでもあれば None。"""
    列名list = [見出しの読み替え.get(見出し, 見出し) for 見出し in 見出しlist]
    return 列名list if all(列名 in CSVの列 for 列名 in 列名list) else None


def 区切りの行か(欄list: list[str]) -> bool:
    return all(set(欄) <= set("-: ") and 欄 != "" for 欄 in 欄list)


def calc箇条書きの行(行list: list[str], ドメイン: str) -> list[語の行]:
    """表でなく `- 列名: 値` の箇条書きで書いたファイルから行を取り出す。`- 語:` が1行の始まりである。"""
    取り出した: list[dict[str, str]] = []
    for 行 in 行list:
        中身 = 行.strip().removeprefix("- ").replace("**", "").replace("：", ":")
        列名, 区切り, 値 = 中身.partition(":")
        列名 = 見出しの読み替え.get(列名.strip(), 列名.strip())
        if not 行.lstrip().startswith("- ") or not 区切り or 列名 not in CSVの列:
            continue
        if 列名 == "語":
            取り出した.append(dict.fromkeys(CSVの列, "") | {"区切られたドメイン": ドメイン})
        if 取り出した:
            取り出した[-1][列名] = 値.strip()
    return [語の行(欄) for 欄 in 取り出した]


def calc表の行(ファイル: Path, 行list: list[str], ドメイン: str) -> ファイルの読み取り結果:
    """ファイルの全行から表の行を取り出す。表の外の行は捨て、表の中で形の合わない行は読めない行にする。

    空行は表を切らない(表の途中に空行を挟んだファイルがある)。表の外の文の行が表を切る。
    箇条書きの語は、表のあるファイルでも取る。表も箇条書きの語も無ければ読めない行にする。
    """
    取り出した: list[語の行] = []
    読めない: list[読めない行] = []
    列名list: list[str] | None = None
    表の数 = 0
    for 番号, 行 in enumerate(行list, start=1):
        if not 行.strip():
            continue
        if not 行.lstrip().startswith("|"):
            列名list = None
            continue
        欄list = 欄に分ける(行)
        if 欄list[0] == "語":
            列名list = 見出しを列名にする(欄list)
            if 列名list is None:
                読めない.append(読めない行(ファイル, 番号, f"知らない見出し: {欄list}"))
            else:
                表の数 += 1
            continue
        if 列名list is None:
            読めない.append(読めない行(ファイル, 番号, "見出しの無い表の行"))
            continue
        if 区切りの行か(欄list):
            continue
        if len(欄list) != len(列名list):
            読めない.append(読めない行(ファイル, 番号, f"欄の数が見出しと違う({len(欄list)} と {len(列名list)})"))
            continue
        欄 = dict.fromkeys(CSVの列, "")
        欄.update(zip(列名list, 欄list))
        if "区切られたドメイン" not in 列名list:
            欄["区切られたドメイン"] = ドメイン
        取り出した.append(語の行(欄))
    取り出した += calc箇条書きの行(行list, ドメイン)
    if 表の数 == 0 and not 取り出した and not 読めない:
        読めない.append(読めない行(ファイル, 0, "表も箇条書きの語も無い"))
    return ファイルの読み取り結果(ファイル, 表の数, 取り出した, 読めない)


def readファイル(ファイル: Path) -> ファイルの読み取り結果:
    ドメイン = ファイル.relative_to(ユビキタス言語のフォルダー).parts[0]
    return calc表の行(ファイル, ファイル.read_text(encoding="utf-8").splitlines(), ドメイン)


def writeCSV(結果: ファイルの読み取り結果) -> None:
    with 結果.ファイル.with_suffix(".csv").open("w", encoding="utf-8", newline="") as 出力:
        書き手 = csv.DictWriter(出力, fieldnames=CSVの列, lineterminator="\r\n")
        書き手.writeheader()
        for 行 in 結果.行list:
            書き手.writerow(行.欄)
    結果.ファイル.unlink()


def main() -> int:
    書く = sys.argv[1:] == ["--書く"]
    if sys.argv[1:] not in ([], ["--書く"]):
        print("引数は [--書く] だけである", file=sys.stderr)
        return 2
    ファイルlist = sorted(ユビキタス言語のフォルダー.glob("*/裁定待ちの語/**/*.md"))
    結果list = [readファイル(ファイル) for ファイル in ファイルlist]
    読めない = [行 for 結果 in 結果list for 行 in 結果.読めない行list]
    print(f"ファイル {len(結果list)}・表 {sum(r.表の数 for r in 結果list)}・行 {sum(len(r.行list) for r in 結果list)}")
    print(f"表が無く箇条書きで読んだファイル {sum(1 for r in 結果list if r.表の数 == 0)}")
    for 行 in 読めない:
        print(f"読めない: {行.ファイル}:{行.行番号} {行.理由}")
    if 読めない:
        print(f"読めない行が {len(読めない)} 件ある。ファイルは変えていない")
        return 1
    if 書く:
        for 結果 in 結果list:
            writeCSV(結果)
        print(f"{len(結果list)} ファイルを CSV にした")
    return 0


if __name__ == "__main__":
    sys.exit(main())
