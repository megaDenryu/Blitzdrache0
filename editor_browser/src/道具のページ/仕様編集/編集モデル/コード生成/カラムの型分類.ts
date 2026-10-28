import type { カラム定義 } from '../カラム定義.ts'
import type { バリアント定義 } from '../バリアント定義.ts'
import type { 仕様シート } from '../仕様シート.ts'
import type { 値オブジェクト基底型, 値オブジェクト定義 } from '../値オブジェクト定義.ts'
import { インライン列挙名 } from './列挙の収集.ts'

// 4言語の生成器はどれも「このカラムはどの種類の値か」を同じ規準で判断し、
// 字面だけを言語ごとに変える。判断はここへ寄せ、各生成器は分類から字面へ写すだけにする。

export type カラムの型分類 =
    | { readonly 区分: '文字列' }
    | { readonly 区分: '数値' }
    | { readonly 区分: '真偽値' }
    | { readonly 区分: 'インライン列挙'; readonly 列挙名: string }
    | { readonly 区分: '値オブジェクト'; readonly 名前: string; readonly 基底型: 値オブジェクト基底型 }

export function カラムを分類する(
    シート: 仕様シート,
    バリアント: バリアント定義,
    カラム: カラム定義,
): カラムの型分類 {
    if (カラム.型.区分 === '値オブジェクト参照') {
        const 値オブジェクト = 値オブジェクトを探す(シート, カラム.型.名前)
        // 定義が消えた独自型を指したままのカラムは、文字列として扱って生成を続ける。
        if (!値オブジェクト) return { 区分: '文字列' }
        return { 区分: '値オブジェクト', 名前: 値オブジェクト.名前, 基底型: 値オブジェクト.基底型 }
    }

    switch (カラム.型.型) {
        case 'number':
            return { 区分: '数値' }
        case 'boolean':
            return { 区分: '真偽値' }
        case 'enum':
            return { 区分: 'インライン列挙', 列挙名: インライン列挙名(バリアント.タグ, カラム.キー) }
        case 'autoid':
        case 'image':
        case 'audio':
        case 'video':
        case 'string':
            return { 区分: '文字列' }
    }
}

export function 値オブジェクトを探す(シート: 仕様シート, 名前: string): 値オブジェクト定義 | undefined {
    return シート.値オブジェクト一覧.find(値オブジェクト => 値オブジェクト.名前 === 名前)
}
