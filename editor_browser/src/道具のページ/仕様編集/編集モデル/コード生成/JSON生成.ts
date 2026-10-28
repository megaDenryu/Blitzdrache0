import type { 仕様シート } from '../仕様シート.ts'
import { カラムを分類する, type カラムの型分類 } from './カラムの型分類.ts'

// 仕様シートからJSONプレビュー文字列を生成する。
// セルの値は画面上ではすべて文字列で持つため、ここで宣言された型に合わせて数値・真偽値へ直す。

export function 仕様JSONを生成する(シート: 仕様シート): string {
    const 行データ一覧 = シート.バリアント一覧.flatMap(バリアント =>
        バリアント.行一覧.map(行 => {
            const 行オブジェクト: Record<string, unknown> = { type: バリアント.タグ }
            for (const カラム of バリアント.カラム一覧) {
                行オブジェクト[カラム.キー] = セルの値を組み立てる(
                    カラムを分類する(シート, バリアント, カラム),
                    行[カラム.キー] ?? '',
                )
            }
            return 行オブジェクト
        }),
    )

    return JSON.stringify(
        {
            sheetName: シート.シート名,
            unionName: シート.共用体名,
            description: シート.説明,
            data: 行データ一覧,
        },
        null,
        2,
    )
}

function セルの値を組み立てる(分類: カラムの型分類, 生値: string): unknown {
    switch (分類.区分) {
        case '数値':
            return Number(生値) || 0
        case '真偽値':
            return 生値 === 'true'
        case '文字列':
        case 'インライン列挙':
            return 生値
        case '値オブジェクト':
            // 列挙の独自型は値そのものを書き、それ以外は型名を添えて包む。
            if (分類.基底型 === 'enum') return 生値
            return { __type: 分類.名前, value: 基底型に合わせて直す(分類.基底型, 生値) }
    }
}

function 基底型に合わせて直す(基底型: 'string' | 'number' | 'boolean', 生値: string): unknown {
    if (基底型 === 'number') return Number(生値) || 0
    if (基底型 === 'boolean') return 生値 === 'true'
    return 生値
}
