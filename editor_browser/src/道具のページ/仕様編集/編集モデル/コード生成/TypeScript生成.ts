import type { 仕様シート } from '../仕様シート.ts'
import { カラムを分類する, type カラムの型分類 } from './カラムの型分類.ts'
import { 列挙の素一覧を集める, 単一値の値オブジェクト一覧 } from './列挙の収集.ts'
import { 節を連ねる } from './節の組み立て.ts'

const 基底型の字面 = { string: 'string', number: 'number', boolean: 'boolean', enum: 'string' } as const

export function TypeScript型定義を生成する(シート: 仕様シート, 共用体名: string): string {
    const 列挙定義一覧 = 列挙の素一覧を集める(シート).map(列挙 => {
        const 字面 = 列挙.選択肢.length > 0 ? 列挙.選択肢.map(項目 => `"${項目}"`).join(' | ') : 'string'
        return `export type ${列挙.名前} = ${字面};`
    })

    const 値オブジェクト型一覧 = 単一値の値オブジェクト一覧(シート).map(
        値オブジェクト =>
            `export type ${値オブジェクト.名前} = { readonly __type: "${値オブジェクト.名前}"; readonly value: ${基底型の字面[値オブジェクト.基底型]}; };`,
    )

    const バリアント型一覧 = シート.バリアント一覧.map(バリアント => {
        const プロパティ一覧 = バリアント.カラム一覧.map(
            カラム => `  readonly ${カラム.キー}: ${フィールド型の字面(カラムを分類する(シート, バリアント, カラム))};`,
        )
        return `export interface ${バリアント.タグ} {\n  readonly type: "${バリアント.タグ}";\n${プロパティ一覧.join('\n')}\n}`
    })

    const 共用体型 =
        シート.バリアント一覧.length > 0
            ? `export type ${共用体名} = ${シート.バリアント一覧.map(バリアント => バリアント.タグ).join(' | ')};`
            : `export type ${共用体名} = never;`

    return 節を連ねる([
        { 見出し: undefined, 本体: `/**\n * [${シート.シート名}] ${シート.説明}\n */` },
        { 見出し: '列挙型 (Enum)', 本体: 列挙定義一覧.join('\n\n') },
        { 見出し: '値オブジェクト (Value Object)', 本体: 値オブジェクト型一覧.join('\n') },
        { 見出し: 'バリアント型', 本体: バリアント型一覧.join('\n\n') },
        { 見出し: '判別共用体', 本体: シート.バリアント一覧.length > 0 ? 共用体型 : '' },
        { 見出し: 'クライアント読み込み関数', 本体: クライアントコード(共用体名) },
    ])
}

function フィールド型の字面(分類: カラムの型分類): string {
    switch (分類.区分) {
        case '文字列':
            return 'string'
        case '数値':
            return 'number'
        case '真偽値':
            return 'boolean'
        case 'インライン列挙':
            return 分類.列挙名
        case '値オブジェクト':
            return 分類.名前
    }
}

function クライアントコード(共用体名: string): string {
    return `export async function load${共用体名}Data(url: string): Promise<${共用体名}[]> {\n  const res = await fetch(url);\n  const json = await res.json();\n  return json.data;\n}`
}
