"""プロジェクトフォルダー直下の `声の指定の表.json` を読み、声の指定の表の型へ読み替える。
形は設計正本(_doc/設計/音の世界と声の再生.md)と説明書(_doc/設計/人物定義の書き方.md の9節)にある。
表のファイルが無いことは誤りにしない(表が無いを返す)。組が違う表と本体の誤りは、全部の理由を並べた道具のErrorにする。
"""

import json
from pathlib import Path

from 声の型 import 声の指定, 声の指定の表, 声の指定の表の項目, 表が無い, 話者, 道具のError

表のファイル名 = "声の指定の表.json"
自分のリリースバージョン = 0
自分の開発バージョン = 0
最上位の鍵 = {"リリースバージョン", "開発バージョン", "話者ごとの声"}
項目の鍵 = {"話者", "声の指定"}
声の指定の必須の鍵 = {"software", "speaker"}
声の指定の鍵 = 声の指定の必須の鍵 | {"mode"}


def read声の指定の表(プロジェクトフォルダー: Path) -> 声の指定の表 | 表が無い:
    パス = プロジェクトフォルダー / 表のファイル名
    if not パス.is_file():
        return 表が無い(パス=パス)
    try:
        テキスト = パス.read_bytes().decode("utf-8-sig")
    except (OSError, UnicodeDecodeError) as 失敗:
        raise 道具のError([f"声の指定の表を読めない: {パス}: {失敗}"]) from 失敗
    return parse声の指定の表(テキスト, パス)


def parse声の指定の表(テキスト: str, パス: Path) -> 声の指定の表:
    """JSON の文を表の型へ読み替える。組が違うか本体に誤りがあれば道具のErrorを送出する。"""
    try:
        値: object = json.loads(テキスト)
    except json.JSONDecodeError as 失敗:
        raise 道具のError([f"声の指定の表を読めない: {パス}: JSON として読めない: {失敗}"]) from 失敗
    if not isinstance(値, dict):
        raise 道具のError([f"声の指定の表を読めない: {パス}: 最上位が JSON のオブジェクトでない"])
    最上位 = {鍵: 中身 for 鍵, 中身 in 値.items() if isinstance(鍵, str)}
    _組を調べる(最上位, パス)
    誤りList: list[str] = []
    項目List = _本体を読み替える(最上位, 誤りList)
    if 誤りList:
        raise 道具のError([f"声の指定の表に誤りがある({len(誤りList)}件): {パス}", *(f"  - {誤り}" for 誤り in 誤りList)])
    return 声の指定の表(項目List=tuple(項目List))


def _整数か(値: object) -> bool:
    return isinstance(値, int) and not isinstance(値, bool)


def _組を調べる(最上位: dict[str, object], パス: Path) -> None:
    リリース = 最上位.get("リリースバージョン")
    開発 = 最上位.get("開発バージョン")
    if not (_整数か(リリース) and _整数か(開発)):
        raise 道具のError([f"声の指定の表に誤りがある(1件): {パス}", "  - リリースバージョンと開発バージョンは整数で書く(どちらも要る)"])
    assert isinstance(リリース, int) and isinstance(開発, int)
    組 = (リリース, 開発)
    自分の組 = (自分のリリースバージョン, 自分の開発バージョン)
    if 組 < 自分の組:
        raise 道具のError([f"古い開発バージョンの形式なので読まなかった: 表の組 {組}、この道具の組 {自分の組}: {パス}"])
    if 組 > 自分の組:
        raise 道具のError([f"新しい開発バージョンの形式なので読まなかった: 表の組 {組}、この道具の組 {自分の組}: {パス}"])


def _本体を読み替える(最上位: dict[str, object], 誤りList: list[str]) -> list[声の指定の表の項目]:
    for 鍵 in sorted(最上位.keys() - 最上位の鍵):
        誤りList.append(f"知らない鍵がある: {鍵}")
    一覧 = 最上位.get("話者ごとの声")
    if not isinstance(一覧, list):
        誤りList.append("話者ごとの声は配列で書く(要る)")
        return []
    項目List: list[声の指定の表の項目] = []
    見た話者: set[str] = set()
    for 番号, 値 in enumerate(一覧):
        項目 = _項目を読み替える(値, f"話者ごとの声[{番号}]", 誤りList)
        if 項目 is None:
            continue
        if 項目.話者 in 見た話者:
            誤りList.append(f"話者ごとの声[{番号}]: 話者「{項目.話者}」が2回ある")
            continue
        見た話者.add(項目.話者)
        項目List.append(項目)
    return 項目List


def _空でない文字列か(値: object) -> bool:
    return isinstance(値, str) and 値 != ""


def _項目を読み替える(値: object, 場所: str, 誤りList: list[str]) -> 声の指定の表の項目 | None:
    if not isinstance(値, dict):
        誤りList.append(f"{場所}: オブジェクトで書く")
        return None
    項目 = {鍵: 中身 for 鍵, 中身 in 値.items() if isinstance(鍵, str)}
    件数 = len(誤りList)
    _鍵を調べる(項目, 項目の鍵, 項目の鍵, 場所, 誤りList)
    名前 = 項目.get("話者")
    if "話者" in 項目 and not _空でない文字列か(名前):
        誤りList.append(f"{場所}.話者: 空でない文字列で書く")
    指定 = _声の指定を読み替える(項目.get("声の指定"), f"{場所}.声の指定", 誤りList) if "声の指定" in 項目 else None
    if len(誤りList) != 件数 or not isinstance(名前, str) or 指定 is None:
        return None
    return 声の指定の表の項目(話者=話者(名前), 声の指定=指定)


def _鍵を調べる(対象: dict[str, object], 要る鍵: set[str], 許す鍵: set[str], 場所: str, 誤りList: list[str]) -> None:
    for 鍵 in sorted(要る鍵 - 対象.keys()):
        誤りList.append(f"{場所}: 鍵「{鍵}」が無い(要る)")
    for 鍵 in sorted(対象.keys() - 許す鍵):
        誤りList.append(f"{場所}: 知らない鍵「{鍵}」がある")


def _声の指定を読み替える(値: object, 場所: str, 誤りList: list[str]) -> 声の指定 | None:
    if not isinstance(値, dict):
        誤りList.append(f"{場所}: オブジェクトで書く")
        return None
    指定 = {鍵: 中身 for 鍵, 中身 in 値.items() if isinstance(鍵, str)}
    件数 = len(誤りList)
    _鍵を調べる(指定, 声の指定の必須の鍵, 声の指定の鍵, 場所, 誤りList)
    for 鍵 in sorted(指定.keys() & 声の指定の鍵):
        if not _空でない文字列か(指定[鍵]):
            誤りList.append(f"{場所}.{鍵}: 空でない文字列で書く")
    if len(誤りList) != 件数:
        return None
    software, speaker, mode = 指定["software"], 指定["speaker"], 指定.get("mode")
    assert isinstance(software, str) and isinstance(speaker, str) and (mode is None or isinstance(mode, str))
    return 声の指定(software=software, speaker=speaker, mode=mode)
