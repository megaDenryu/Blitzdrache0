import { 組み込みのどれかか } from '../カラム型.ts'
import type { 仕様シート } from '../仕様シート.ts'
import type { 値オブジェクト定義 } from '../値オブジェクト定義.ts'

// 4言語の生成器はいずれも「シートに現れる列挙型を全部集める」ところから始まる。
// 集め方は言語によらず同じなので、ここで1度だけ書く。言語ごとに違うのは字面だけである。

export interface 列挙の素 {
    readonly 名前: string
    readonly 選択肢: readonly string[]
}

// 値オブジェクトとして定義された列挙と、カラムに直接書かれたインライン列挙の両方を集める。
// インライン列挙の名前は「バリアントのタグ＋カラム名」で作る。
export function 列挙の素一覧を集める(シート: 仕様シート): readonly 列挙の素[] {
    const 収集結果: 列挙の素[] = []

    for (const 値オブジェクト of シート.値オブジェクト一覧) {
        if (値オブジェクト.基底型 === 'enum') {
            収集結果.push({ 名前: 値オブジェクト.名前, 選択肢: 値オブジェクト.列挙選択肢 ?? [] })
        }
    }

    for (const バリアント of シート.バリアント一覧) {
        for (const カラム of バリアント.カラム一覧) {
            if (組み込みのどれかか(カラム.型, 'enum')) {
                収集結果.push({
                    名前: インライン列挙名(バリアント.タグ, カラム.キー),
                    選択肢: カラム.列挙選択肢 ?? [],
                })
            }
        }
    }

    return 収集結果
}

export function インライン列挙名(バリアントタグ: string, カラムキー: string): string {
    return `${バリアントタグ}${先頭大文字(カラムキー)}`
}

export function 先頭大文字(文字列: string): string {
    if (!文字列) return ''
    return 文字列.charAt(0).toUpperCase() + 文字列.slice(1)
}

// 非列挙の値オブジェクト（1つの値を包むだけの独自型）。
export function 単一値の値オブジェクト一覧(シート: 仕様シート): readonly 値オブジェクト定義[] {
    return シート.値オブジェクト一覧.filter(値オブジェクト => 値オブジェクト.基底型 !== 'enum')
}
