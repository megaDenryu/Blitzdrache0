import type { 仕様シート } from '../仕様シート.ts'
import { カラムを分類する, type カラムの型分類 } from './カラムの型分類.ts'
import { 列挙の素一覧を集める, 単一値の値オブジェクト一覧 } from './列挙の収集.ts'
import { 識別子にする } from './識別子の正規化.ts'
import { 節を連ねる } from './節の組み立て.ts'

const 基底型の字面 = { string: 'String', number: 'f64', boolean: 'bool', enum: 'String' } as const

const 導出属性 = '#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]'

export function Rust型定義を生成する(シート: 仕様シート, 共用体名: string): string {
    const 列挙定義一覧 = 列挙の素一覧を集める(シート).map(列挙 => {
        const 選択肢一覧 = 列挙.選択肢.map(
            項目 => `    #[serde(rename = "${項目}")]\n    ${識別子にする(項目)},`,
        )
        return `${導出属性}\npub enum ${列挙.名前} {\n${選択肢一覧.join('\n')}\n}`
    })

    const 値オブジェクト型一覧 = 単一値の値オブジェクト一覧(シート).map(
        値オブジェクト =>
            `#[derive(Debug, Clone, Serialize, Deserialize)]\npub struct ${値オブジェクト.名前}(pub ${基底型の字面[値オブジェクト.基底型]});`,
    )

    const 選択肢一覧 = シート.バリアント一覧.map(バリアント => {
        const フィールド一覧 = バリアント.カラム一覧.map(
            カラム => `        pub ${カラム.キー}: ${フィールド型の字面(カラムを分類する(シート, バリアント, カラム))},`,
        )
        return `    ${バリアント.タグ} {\n${フィールド一覧.join('\n')}\n    },`
    })

    const 共用体enum =
        選択肢一覧.length > 0
            ? `${導出属性}\n#[serde(tag = "type")]\npub enum ${共用体名} {\n${選択肢一覧.join('\n')}\n}`
            : ''

    return 節を連ねる([
        { 見出し: undefined, 本体: `/// [${シート.シート名}] ${シート.説明}\nuse serde::{Serialize, Deserialize};` },
        { 見出し: '列挙型 (Enum)', 本体: 列挙定義一覧.join('\n\n') },
        { 見出し: '値オブジェクト (Value Object)', 本体: 値オブジェクト型一覧.join('\n\n') },
        { 見出し: '判別共用体', 本体: 共用体enum },
    ])
}

function フィールド型の字面(分類: カラムの型分類): string {
    switch (分類.区分) {
        case '文字列':
            return 'String'
        case '数値':
            return 'f64'
        case '真偽値':
            return 'bool'
        case 'インライン列挙':
            return 分類.列挙名
        case '値オブジェクト':
            return 分類.名前
    }
}
