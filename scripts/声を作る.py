"""声を作る: 台詞の行ごとの声(WAV)を ONE.O.NET に頼んで `声/` へそろえ、声の過不足の一覧を出す。

呼び出し側との約束:
  python scripts/声を作る.py --project <プロジェクトフォルダー>          声の無い台詞の声を作ってから、過不足の一覧を出す
  python scripts/声を作る.py --project <プロジェクトフォルダー> --list   ONE.O.NET に触らず、声のフォルダーを変えず、声の過不足の一覧だけを出す
  リポジトリのルートで走らせる。相対パスの --project は、走らせた場所を基準にする。Python 3.11 以上、標準ライブラリだけで動く。
  先に ONE.O.NET(http://localhost:7601 に固定)と音声ソフトを起動しておく(既定の使い方で、作る声があるとき)。
読むもの:
  <プロジェクトフォルダー>/声の指定の表.json  話者ごとの声の指定(無ければ全部の話者が声の指定の無い話者)
  `cargo xtask list-dialogue --project <絶対パス> --json` の標準出力(この道具が子プロセスで1回走らせる。cargo のビルドが走るので時間がかかる)
書くもの:
  <プロジェクトフォルダー>/声/<台詞の識別子>.wav  まだ無い識別子だけ。書きかけは `<識別子>.<プロセスの番号>.書きかけ` に書き終えてから名前を変える
標準出力: 進み具合と声の過不足の一覧の文(UTF-8)。機械で読む出力は無い。
終了コード:
  0  頼まれたことを全部した(声の指定が無い話者・台詞の一覧に無い声などがあっても、並べるだけで0である)
  1  台詞の一覧を得られない・声の指定の表を読めない・ONE.O.NET に頼めない・1行でも声を作れなかった
  2  引数の誤り
終了コードが1でも、それまでに置いた声は残る。走らせ直すと、まだ無い声だけを作る。
設計は _doc/設計/音の世界と声の再生.md、使い方は _doc/設計/人物定義の書き方.md の9節にある。
"""

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / "声を作る"))  # 部品は同名のフォルダーに置く(入口のパスは変えない)

from 声のフォルダー import 声のフォルダー  # noqa: E402
from 声の型 import 道具のError  # noqa: E402
from 台詞の一覧を得る import read台詞の一覧  # noqa: E402
from 声の指定の表を読む import read声の指定の表  # noqa: E402
from 声を作って置く import 作って置く  # noqa: E402
from 過不足の一覧を作る import calc声の過不足の一覧  # noqa: E402
from 過不足の一覧を出す import print作った結果, print声の過不足の一覧  # noqa: E402

リポジトリのルート = Path(__file__).resolve().parent.parent


def main(引数List: list[str]) -> int:
    sys.stdout.reconfigure(encoding="utf-8")  # type: ignore[attr-defined]  # 話者の名前に cp932 に無い文字があるため
    sys.stderr.reconfigure(encoding="utf-8")  # type: ignore[attr-defined]
    引数 = _引数を解釈する(引数List)
    プロジェクトフォルダー = Path(引数.project).resolve()
    try:
        return _走らせる(プロジェクトフォルダー, 引数.list)
    except 道具のError as 失敗:
        print("\n".join(失敗.文List), file=sys.stderr)
        return 1


def _引数を解釈する(引数List: list[str]) -> argparse.Namespace:
    解釈器 = argparse.ArgumentParser(description="台詞の行ごとの声を ONE.O.NET に頼んで声/ へそろえ、過不足の一覧を出す")
    解釈器.add_argument("--project", required=True, help="プロジェクトフォルダー")
    解釈器.add_argument("--list", action="store_true", help="ONE.O.NET に触らず、声の過不足の一覧だけを出す")
    return 解釈器.parse_args(引数List)


def _走らせる(プロジェクトフォルダー: Path, 一覧だけか: bool) -> int:
    台詞 = read台詞の一覧(リポジトリのルート, プロジェクトフォルダー)
    表 = read声の指定の表(プロジェクトフォルダー)
    置き場 = 声のフォルダー.fromプロジェクトフォルダー(プロジェクトフォルダー)
    最初の状況 = calc声の過不足の一覧(台詞, 表, 置き場.iter名前())
    if 一覧だけか:
        print声の過不足の一覧(最初の状況)
        return 0
    結果 = 作って置く(最初の状況.作る声List, 置き場)
    print作った結果(結果)
    print声の過不足の一覧(calc声の過不足の一覧(台詞, 表, 置き場.iter名前()))
    return 1 if 結果.作れなかった行List or 結果.全体の失敗 is not None else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
