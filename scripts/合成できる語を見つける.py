"""ユビキタス言語に登録された語のうち、ドメイン用語でない見込みが高いもの(D判定)を見つける。

D判定とは、オーナーが PR #694 で決めた見分け方で、ドメイン用語の一覧に出てくる語から機械的に組み立てられる語と、
接頭語か接尾語の付いた語のことである。D判定の語の約9割はドメイン用語でない見込みである。この道具は見つけて
理由を書くだけで、消すかどうかは決めない(決めるのは読む人)。

見つけ方(この順に当て、最初に当たったものを理由にする):
1. 識別子の注記: 語の欄に `(型の名前)`・`(関連関数の名前)` のような「〜の名前」の注記が付いているか、`型::関数` のように Rust のパスで書いてある
2. 接頭語: 名前の頭が、規約 `命名.md` の操作の言葉(`try_`・`from`・`to`・`with`・`calc`・`iter` など)である
3. 接尾語: 名前の末尾が、役割の言葉(`List`・`Set`・`Map`・`Kind`・`Error`・`def` と、その小文字)である
4. 合成: 名前を、ほかの登録された語と、つなぎの語(`の`・`を`・`と` など)だけに区切れる(2つ以上に区切れ、
   1つ以上がほかの登録された語であること)

読むもの: `_doc/計画/ユビキタス言語/*/裁定待ちの語/**/*.csv`(`scripts/裁定待ちの語をCSVにする.py` が書いたもの)と、
`_doc/計画/ユビキタス言語/**/確定した語.md` の `- **語**:` の行。語の欄の `・` で区切った名前を1つずつ数え、
注記の括弧と `` ` `` は外す。語の一覧は、裁定待ちの語と確定した語を合わせたもの(登録の全部)である。

呼び出し側との約束:
- 引数: `[--出力 <CSV のパス>]`。付けないときは標準出力へ CSV を書く
- 作業ディレクトリ: リポジトリのルート
- 出力の CSV の列: ファイル・語・判定(`D` か `未判定`)・理由。1行が1つの名前である
- 標準エラー: 読んだファイルの数・名前の数・判定ごとの数・読めなかった行
- 終了コード: 0 は全部読めた。1 は語の欄が空の行があった(その行は出力に `読めない` として書く)

検査していないこと: 合成できない名前がドメイン用語であるか(未判定はドメイン用語の証しではない)。
一般の日本語の語(位置・速度など)は、一覧に登録されていなければ部品として数えないので、それだけでできた名前は
合成として見つからない。
"""

from __future__ import annotations

import csv
import re
import sys
from dataclasses import dataclass
from enum import Enum
from pathlib import Path

ユビキタス言語のフォルダー = Path("_doc/計画/ユビキタス言語")
操作の言葉の接頭語 = (
    "try_", "find", "calc", "check", "apply", "into", "to_", "to", "from", "new", "on", "set", "with",
    "step", "update", "read", "write", "parse", "print", "render", "take", "iter", "is_", "has_",
)
役割の言葉の接尾語 = ("List", "Set", "Map", "Kind", "Error", "def", "list", "set", "map", "kind", "error")
つなぎの語 = ("ごとの", "から", "まで", "の", "を", "と", "が", "で", "に", "へ", "や")
識別子の注記 = re.compile(r"[(（][^()（）]*の名前[)）]")
括弧の注記 = re.compile(r"[(（][^()（）]*[)）]")


class 判定(Enum):
    D = "D"
    未判定 = "未判定"
    読めない = "読めない"


@dataclass(frozen=True)
class 登録された名前:
    ファイル: Path
    名前: str
    識別子の注記がある: bool


@dataclass(frozen=True)
class 判定の結果:
    名前: 登録された名前
    判定: 判定
    理由: str


def 括弧の外の中黒で分ける(語の欄: str) -> list[str]:
    """`・` で区切る。括弧の中の `・`(`(型の名前・関連関数の名前)` など)では区切らない。"""
    部分list = [""]
    深さ = 0
    for 文字 in 語の欄:
        深さ += 1 if 文字 in "(（" else -1 if 文字 in ")）" else 0
        if 文字 == "・" and 深さ <= 0:
            部分list.append("")
        else:
            部分list[-1] += 文字
    return 部分list


def 語の欄を名前に分ける(ファイル: Path, 語の欄: str) -> list[登録された名前]:
    名前list = []
    for 部分 in 括弧の外の中黒で分ける(語の欄):
        注記あり = bool(識別子の注記.search(部分))
        名前 = 括弧の注記.sub("", 部分).replace("`", "").strip()
        if 名前:
            名前list.append(登録された名前(ファイル, 名前, 注記あり))
    return 名前list


def read裁定待ちの語(ファイル: Path) -> tuple[list[登録された名前], list[Path]]:
    with ファイル.open(encoding="utf-8", newline="") as 入力:
        行list = list(csv.DictReader(入力))
    空の行 = [ファイル for 行 in 行list if not 行.get("語", "").strip()]
    return [n for 行 in 行list for n in 語の欄を名前に分ける(ファイル, 行.get("語", ""))], 空の行


def read確定した語(ファイル: Path) -> list[登録された名前]:
    名前list = []
    for 行 in ファイル.read_text(encoding="utf-8").splitlines():
        見つけた = re.match(r"\s*-\s*\*\*(.+?)\*\*", 行)
        if 見つけた:
            名前list.extend(語の欄を名前に分ける(ファイル, 見つけた.group(1)))
    return 名前list


def 区切り方を探す(名前: str, 部品set: frozenset[str], 語set: frozenset[str]) -> list[str] | None:
    """名前を部品だけに区切る区切り方を1つ返す。2つ以上に区切れ、1つ以上が登録された語のものに限る。"""
    最長 = max((len(部品) for 部品 in 部品set), default=0)
    途中: list[list[str] | None] = [None] * (len(名前) + 1)
    途中[0] = []
    for 終わり in range(1, len(名前) + 1):
        for 始まり in range(max(0, 終わり - 最長), 終わり):
            前 = 途中[始まり]
            if 前 is not None and 名前[始まり:終わり] in 部品set:
                途中[終わり] = [*前, 名前[始まり:終わり]]
                break
    結果 = 途中[len(名前)]
    if 結果 is None or len(結果) < 2 or not any(部品 in 語set for 部品 in 結果):
        return None
    return 結果


def 判定する(名前: 登録された名前, 語set: frozenset[str]) -> 判定の結果:
    if 名前.識別子の注記がある:
        return 判定の結果(名前, 判定.D, "識別子の注記(〜の名前)が付いている")
    if "::" in 名前.名前:
        return 判定の結果(名前, 判定.D, "Rust のパス(::)で書いた識別子")
    接頭語 = next((語 for 語 in 操作の言葉の接頭語 if 名前.名前.startswith(語) and len(名前.名前) > len(語)), None)
    if 接頭語:
        return 判定の結果(名前, 判定.D, f"接頭語 {接頭語}")
    接尾語 = next((語 for 語 in 役割の言葉の接尾語 if 名前.名前.endswith(語) and len(名前.名前) > len(語)), None)
    if 接尾語:
        return 判定の結果(名前, 判定.D, f"接尾語 {接尾語}")
    ほかの語 = 語set - {名前.名前}
    区切り = 区切り方を探す(名前.名前, ほかの語 | frozenset(つなぎの語), ほかの語)
    if 区切り:
        return 判定の結果(名前, 判定.D, "合成: " + " + ".join(区切り))
    return 判定の結果(名前, 判定.未判定, "")


def writeCSV(結果list: list[判定の結果], 出力先: Path | None) -> None:
    出力 = 出力先.open("w", encoding="utf-8", newline="") if 出力先 else sys.stdout
    書き手 = csv.writer(出力, lineterminator="\r\n")
    書き手.writerow(["ファイル", "語", "判定", "理由"])
    for 結果 in 結果list:
        書き手.writerow([結果.名前.ファイル.as_posix(), 結果.名前.名前, 結果.判定.value, 結果.理由])
    if 出力先:
        出力.close()


def main() -> int:
    引数 = sys.argv[1:]
    if 引数 not in ([],) and not (len(引数) == 2 and 引数[0] == "--出力"):
        print("引数は [--出力 <CSV のパス>] だけである", file=sys.stderr)
        return 2
    出力先 = Path(引数[1]) if 引数 else None
    待ちのファイルlist = sorted(ユビキタス言語のフォルダー.glob("*/裁定待ちの語/**/*.csv"))
    確定のファイルlist = sorted(ユビキタス言語のフォルダー.glob("**/確定した語.md"))
    待ちの名前: list[登録された名前] = []
    空の行: list[Path] = []
    for ファイル in 待ちのファイルlist:
        名前list, 空 = read裁定待ちの語(ファイル)
        待ちの名前 += 名前list
        空の行 += 空
    確定の名前 = [n for ファイル in 確定のファイルlist for n in read確定した語(ファイル)]
    語set = frozenset(n.名前 for n in 待ちの名前 + 確定の名前)
    結果list = [判定する(n, 語set) for n in 待ちの名前]
    結果list += [判定の結果(登録された名前(f, "", False), 判定.読めない, "語の欄が空") for f in 空の行]
    writeCSV(結果list, 出力先)
    数 = {値: sum(1 for r in 結果list if r.判定 is 値) for 値 in 判定}
    print(f"裁定待ちのファイル {len(待ちのファイルlist)}・確定した語のファイル {len(確定のファイルlist)}", file=sys.stderr)
    print(f"名前 {len(待ちの名前)}(一覧の語 {len(語set)})・" + "・".join(f"{k.value} {v}" for k, v in 数.items()), file=sys.stderr)
    return 1 if 空の行 else 0


if __name__ == "__main__":
    sys.exit(main())
