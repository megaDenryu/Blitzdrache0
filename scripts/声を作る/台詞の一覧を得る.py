"""`cargo xtask list-dialogue --project <絶対パス> --json` を子プロセスで1回走らせ、標準出力の JSON を台詞の一覧の型へ読み替える。
台詞の識別子の導き方は Rust の側の1か所にあるので、この道具は計算せず、出力された値を使う。
JSON の形は xtask の台詞の一覧(crates/blitz_person_editing_core/examples/人物と会話のコマンド/)が出す。使う欄が無いか型が違えば、欄の場所を示して止まる。
"""

import json
import subprocess
from pathlib import Path
from typing import TypeVar

from 声のファイルの名前の決まり import 台詞の識別子の形
from 声の型 import 人物の識別子, 台詞の一覧, 台詞の行, 台詞の識別子, 会話の種類, 話者, 道具のError

型 = TypeVar("型")


def read台詞の一覧(リポジトリのルート: Path, プロジェクトフォルダー: Path) -> 台詞の一覧:
    """標準エラー(cargo のビルドの進み具合)は端末へそのまま流し、標準出力だけを受ける。"""
    コマンド = ["cargo", "xtask", "list-dialogue", "--project", str(プロジェクトフォルダー), "--json"]
    try:
        結果 = subprocess.run(コマンド, cwd=リポジトリのルート, stdout=subprocess.PIPE, check=False)
    except OSError as 失敗:
        raise 道具のError([f"台詞の一覧を得られない: cargo を起動できない: {失敗}"]) from 失敗
    return parse台詞の一覧(結果.stdout, 結果.returncode)


def parse台詞の一覧(標準出力: bytes, 終了コード: int) -> 台詞の一覧:
    """list-dialogue の標準出力と終了コードを読み替える。失敗の JSON は、理由をそのまま出して止まる。"""
    try:
        値: object = json.loads(標準出力.decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError) as 失敗:
        raise 道具のError([f"台詞の一覧を得られない: 終了コード{終了コード}。標準出力を JSON として読めない: {失敗}"]) from 失敗
    全体 = _オブジェクト(値, "最上位")
    if _欄(全体, "コマンド", str, "最上位") != "list-dialogue":
        raise 道具のError(["台詞の一覧を得られない: 最上位の「コマンド」が list-dialogue でない"])
    if 終了コード != 0 or _欄(全体, "成功", bool, "最上位") is not True:
        raise 道具のError(_失敗の文List(全体, 終了コード))
    行List: list[台詞の行] = []
    人物List = _配列(全体, "人物", "最上位")
    for 人物の番号, 人物の値 in enumerate(人物List):
        行List.extend(_人物の行を読み替える(人物の値, f"人物[{人物の番号}]"))
    return 台詞の一覧(行List=tuple(行List))


def _失敗の文List(全体: dict[str, object], 終了コード: int) -> list[str]:
    文List = [f"台詞の一覧を得られない: 終了コード{終了コード}"]
    問題 = 全体.get("問題")
    if isinstance(問題, list):
        for 件 in 問題:
            表示 = _オブジェクト(件, "問題").get("表示") if isinstance(件, dict) else None
            文List.append(f"  - {表示 if isinstance(表示, str) else 件}")
    理由 = 全体.get("理由")
    if isinstance(理由, str):
        文List.append(f"  理由: {理由}")
    return 文List


def _人物の行を読み替える(値: object, 場所: str) -> list[台詞の行]:
    人物 = _オブジェクト(値, 場所)
    識別子 = 人物の識別子(_欄(人物, "人物の識別子", str, 場所))
    名前 = _欄(人物, "名前", str, 場所)
    行List: list[台詞の行] = []
    for 場面の番号, 場面の値 in enumerate(_配列(人物, "場面", 場所)):
        場面の場所 = f"{場所}.場面[{場面の番号}]"
        場面 = _オブジェクト(場面の値, 場面の場所)
        番号 = _欄(場面, "場面番号", int, 場面の場所)
        for 種類 in 会話の種類:
            行の値List = _場面の会話を読む(場面, 種類, 場面の場所, 名前, 番号)
            for 行の値 in 行の値List:
                行List.append(
                    _行を読み替える(
                        値=行の値, 場所=f"{場面の場所}.{種類.value}", 人物=識別子, 人物の名前=名前, 場面番号=番号, 種類=種類
                    )
                )
    return 行List


def _場面の会話を読む(場面: dict[str, object], 種類: 会話の種類, 場面の場所: str, 人物の名前: str, 場面番号: int) -> list[object]:
    """`再度の会話` だけが null を取りうる(会話の行が無い)。`会話` の null は、どの人物のどの場面かを添えて止まる。"""
    if 種類.value not in 場面:
        raise 道具のError([f"台詞の一覧の形が違う: {場面の場所}.{種類.value} が無い"])
    if 場面[種類.value] is None:
        if 種類 is 会話の種類.再度の会話:
            return []
        raise 道具のError([f"台詞の一覧の形が違う: {場面の場所}.{種類.value} が null である(人物「{人物の名前}」の場面{場面番号})"])
    return _配列(場面, 種類.value, 場面の場所)


def _行を読み替える(値: object, 場所: str, 人物: 人物の識別子, 人物の名前: str, 場面番号: int, 種類: 会話の種類) -> 台詞の行:
    行 = _オブジェクト(値, 場所)
    識別子 = _欄(行, "台詞の識別子", str, 場所)
    if 台詞の識別子の形.fullmatch(識別子) is None:
        raise 道具のError([f"台詞の一覧の形が違う: {場所}.台詞の識別子 が16桁の小文字の16進でない: {識別子}"])
    return 台詞の行(
        人物の識別子=人物,
        人物の名前=人物の名前,
        場面番号=場面番号,
        会話の種類=種類,
        行番号=_欄(行, "行番号", int, 場所),
        話者=話者(_欄(行, "話者", str, 場所)),
        文=_欄(行, "文", str, 場所),
        識別子=台詞の識別子(識別子),
    )


def _オブジェクト(値: object, 場所: str) -> dict[str, object]:
    if not isinstance(値, dict):
        raise 道具のError([f"台詞の一覧の形が違う: {場所} がオブジェクトでない"])
    return {鍵: 中身 for 鍵, 中身 in 値.items() if isinstance(鍵, str)}


def _欄(対象: dict[str, object], 名前: str, 期待する型: type[型], 場所: str) -> 型:
    if 名前 not in 対象:
        raise 道具のError([f"台詞の一覧の形が違う: {場所}.{名前} が無い"])
    値 = 対象[名前]
    if not isinstance(値, 期待する型) or (期待する型 is int and isinstance(値, bool)):
        raise 道具のError([f"台詞の一覧の形が違う: {場所}.{名前} が{期待する型.__name__}でない"])
    return 値


def _配列(対象: dict[str, object], 名前: str, 場所: str) -> list[object]:
    if 名前 not in 対象:
        raise 道具のError([f"台詞の一覧の形が違う: {場所}.{名前} が無い"])
    値 = 対象[名前]
    if not isinstance(値, list):
        raise 道具のError([f"台詞の一覧の形が違う: {場所}.{名前} が配列でない"])
    return list(値)
