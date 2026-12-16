"""`scripts/合成できる語を見つける.py` が D と判定した名前を、裁定待ちの語の CSV から消す。

D判定の語は、ドメイン用語でない見込みが高い語である(見分け方は `scripts/合成できる語を見つける.py` の説明)。
オーナーは、D判定の語を全部消すと決めた(Blitzdrache0 PR #694 の後)。消すかどうかを、この道具は判断しない。
渡された判定の CSV の `D` の行を、そのとおりに消すだけである。

消し方:
- 語の欄を `・`(括弧の外)で区切った名前のうち、判定の CSV で同じファイル・同じ名前が `D` のものを除く
- 名前が1つも残らない行は消す。行が1つも残らないファイルは消す
- 残った行は、見出しと列の順を変えずに、改行 CRLF で書き直す

呼び出し側との約束:
- 引数: `<判定の CSV>`(`scripts/合成できる語を見つける.py --出力` が書いたもの)
- 作業ディレクトリ: リポジトリのルート
- 標準出力: 消した名前・行・ファイルの数
- 終了コード: 0 は書き終えた。2 は引数の誤り

検査していないこと: 消したファイルを指す参照が残っていないか(`cargo xtask conform-docs` で見る)。
"""

from __future__ import annotations

import csv
import sys
from collections import defaultdict
from pathlib import Path

from 合成できる語を見つける import 括弧の外の中黒で分ける, 括弧の注記


def read消す名前(判定のCSV: Path) -> dict[str, set[str]]:
    消す名前: dict[str, set[str]] = defaultdict(set)
    with 判定のCSV.open(encoding="utf-8", newline="") as 入力:
        for 行 in csv.DictReader(入力):
            if 行["判定"] == "D":
                消す名前[行["ファイル"]].add(行["語"])
    return 消す名前


def 名前に直す(部分: str) -> str:
    return 括弧の注記.sub("", 部分).replace("`", "").strip()


def 語の欄から除く(語の欄: str, 消す名前: set[str]) -> str:
    残す部分 = [部分 for 部分 in 括弧の外の中黒で分ける(語の欄) if 名前に直す(部分) and 名前に直す(部分) not in 消す名前]
    return "・".join(部分.strip() for 部分 in 残す部分)


def ファイルから消す(ファイル: Path, 消す名前: set[str]) -> tuple[int, bool]:
    """消した行の数と、ファイルごと消したかを返す。"""
    with ファイル.open(encoding="utf-8", newline="") as 入力:
        読み手 = csv.DictReader(入力)
        見出し = list(読み手.fieldnames or [])
        行list = list(読み手)
    残す行list = []
    for 行 in 行list:
        行["語"] = 語の欄から除く(行["語"], 消す名前)
        if 行["語"]:
            残す行list.append(行)
    if not 残す行list:
        ファイル.unlink()
        return len(行list), True
    with ファイル.open("w", encoding="utf-8", newline="") as 出力:
        書き手 = csv.DictWriter(出力, fieldnames=見出し, lineterminator="\r\n")
        書き手.writeheader()
        書き手.writerows(残す行list)
    return len(行list) - len(残す行list), False


def main() -> int:
    if len(sys.argv) != 2:
        print("引数は <判定の CSV> だけである", file=sys.stderr)
        return 2
    消す名前 = read消す名前(Path(sys.argv[1]))
    消した行 = 消したファイル = 0
    for ファイル名, 名前set in sorted(消す名前.items()):
        行の数, ファイルごと = ファイルから消す(Path(ファイル名), 名前set)
        消した行 += 行の数
        消したファイル += ファイルごと
    消した名前 = sum(len(名前set) for 名前set in 消す名前.values())
    print(f"消した名前 {消した名前}・消した行 {消した行}・消したファイル {消したファイル}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
