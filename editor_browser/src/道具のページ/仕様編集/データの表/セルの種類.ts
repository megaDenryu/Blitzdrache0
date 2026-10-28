import type { 仕様カラム素データ, 値オブジェクト素データ } from '../../../生成/仕様編集.ts'
import {
    カラム型のメディア種別,
    カラム型を文字列から作る,
    値オブジェクト名,
    組み込みのどれかか,
    type カラム型,
} from '../編集モデル/カラム型.ts'
import type { メディア種別 } from '../編集モデル/メディア種別.ts'
import { 素データが等しいか } from '../ページの状態/素データの等しさ.ts'

// セルの種類とは、データの表のセルの作り分けのことである。自動IDは読み取り専用、メディアは拡大とファイルの落とし込み、選択は選択肢から選ぶ、文字列は自由に打つ。
export type セルの種類 =
    | { readonly 区分: '自動ID' }
    | { readonly 区分: 'メディア'; readonly 種別: メディア種別 }
    | { readonly 区分: '選択'; readonly 選択肢List: readonly string[] }
    | { readonly 区分: '文字列' }

export function セルの種類が等しいか(左: セルの種類 | undefined, 右: セルの種類): boolean {
    return 素データが等しいか(左, 右)
}

export function セルの種類を並べる(
    カラムList: readonly 仕様カラム素データ[],
    値オブジェクトList: readonly 値オブジェクト素データ[],
): readonly セルの種類[] {
    return カラムList.map((カラム) => セルの種類を判定する(カラム, 値オブジェクトList))
}

function セルの種類を判定する(カラム: 仕様カラム素データ, 値オブジェクトList: readonly 値オブジェクト素データ[]): セルの種類 {
    const 型 = カラム型を文字列から作る(カラム.type)
    if (組み込みのどれかか(型, 'autoid')) return { 区分: '自動ID' }
    const 種別 = カラム型のメディア種別(型)
    if (種別 !== undefined) return { 区分: 'メディア', 種別 }
    const 選択肢List = 選べる値を探す(カラム, 型, 値オブジェクトList)
    return 選択肢List === undefined ? { 区分: '文字列' } : { 区分: '選択', 選択肢List }
}

function 選べる値を探す(
    カラム: 仕様カラム素データ,
    型: カラム型,
    値オブジェクトList: readonly 値オブジェクト素データ[],
): readonly string[] | undefined {
    if (組み込みのどれかか(型, 'boolean')) return ['true', 'false']
    if (組み込みのどれかか(型, 'enum')) return カラム.options ?? []
    const 参照先 = 値オブジェクトList.find((値オブジェクト) => 値オブジェクト.name === 値オブジェクト名(型))
    return 参照先?.baseType === 'enum' ? (参照先.options ?? []) : undefined
}
