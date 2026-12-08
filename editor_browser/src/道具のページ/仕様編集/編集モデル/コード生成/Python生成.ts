import type { 仕様シート } from '../仕様シート.ts'
import { カラムを分類する, type カラムの型分類 } from './カラムの型分類.ts'
import { 列挙の素一覧を集める, 単一値の値オブジェクト一覧 } from './列挙の収集.ts'
import { 識別子にする } from './識別子の正規化.ts'
import { 節を連ねる } from './節の組み立て.ts'

const 基底型の字面 = { string: 'str', number: 'float', boolean: 'bool', enum: 'str' } as const

export function Python型定義を生成する(シート: 仕様シート, 共用体名: string): string {
    const 列挙定義一覧 = 列挙の素一覧を集める(シート).map(列挙 => {
        const 選択肢一覧 = 列挙.選択肢.map(項目 => `    ${識別子にする(項目)} = "${項目}"`)
        const 中身 = 選択肢一覧.length > 0 ? 選択肢一覧.join('\n') : '    pass'
        return `class ${列挙.名前}(str, Enum):\n${中身}`
    })

    const 値オブジェクト定義一覧 = 単一値の値オブジェクト一覧(シート).map(
        値オブジェクト =>
            `@dataclass\nclass ${値オブジェクト.名前}:\n    value: ${基底型の字面[値オブジェクト.基底型]}`,
    )

    // 既定値を持つ`type`を先に置くと、既定値なしのフィールドが後続してdataclassが構築時に落ちる。
    // フィールドを先に並べ、`type`を最後に置く。
    const バリアント定義一覧 = シート.バリアント一覧.map(バリアント => {
        const フィールド一覧 = バリアント.カラム一覧.map(
            カラム =>
                `    ${識別子にする(カラム.キー)}: ${フィールド型の字面(カラムを分類する(シート, バリアント, カラム))}`,
        )
        const 末尾 = `    type: str = "${バリアント.タグ}"`
        return `@dataclass\nclass ${バリアント.タグ}:\n${[...フィールド一覧, 末尾].join('\n')}`
    })

    const 共用体宣言 =
        シート.バリアント一覧.length > 0
            ? `${共用体名} = Union[${シート.バリアント一覧.map(バリアント => バリアント.タグ).join(', ')}]`
            : `${共用体名} = None`

    return 節を連ねる(
        [
            {
                見出し: undefined,
                本体: `# [${シート.シート名}] ${シート.説明}\nfrom dataclasses import dataclass\nfrom enum import Enum\nfrom typing import Union`,
            },
            { 見出し: '列挙型 (Enum)', 本体: 列挙定義一覧.join('\n\n') },
            { 見出し: '値オブジェクト (Value Object)', 本体: 値オブジェクト定義一覧.join('\n\n') },
            { 見出し: 'バリアント型', 本体: バリアント定義一覧.join('\n\n') },
            { 見出し: '判別共用体', 本体: 共用体宣言 },
        ],
        '#',
    )
}

function フィールド型の字面(分類: カラムの型分類): string {
    switch (分類.区分) {
        case '文字列':
            return 'str'
        case '数値':
            return 'float'
        case '真偽値':
            return 'bool'
        case 'インライン列挙':
            return 分類.列挙名
        case '値オブジェクト':
            return 分類.名前
    }
}
