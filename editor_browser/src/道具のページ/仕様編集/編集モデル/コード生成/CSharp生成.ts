import type { 仕様シート } from '../仕様シート.ts'
import { カラムを分類する, type カラムの型分類 } from './カラムの型分類.ts'
import { 列挙の素一覧を集める, 単一値の値オブジェクト一覧 } from './列挙の収集.ts'
import { 識別子にする } from './識別子の正規化.ts'
import { 節を連ねる } from './節の組み立て.ts'

const 基底型の字面 = { string: 'string', number: 'double', boolean: 'bool', enum: 'string' } as const

export function CSharp型定義を生成する(シート: 仕様シート, 共用体名: string): string {
    const 列挙定義一覧 = 列挙の素一覧を集める(シート).map(列挙 => {
        const 選択肢一覧 = 列挙.選択肢.map(項目 => `    ${識別子にする(項目)},`)
        return `public enum ${列挙.名前} {\n${選択肢一覧.join('\n')}\n}`
    })

    const 値オブジェクト型一覧 = 単一値の値オブジェクト一覧(シート).map(
        値オブジェクト =>
            `public record ${値オブジェクト.名前}(${基底型の字面[値オブジェクト.基底型]} Value);`,
    )

    const バリアント型一覧 = シート.バリアント一覧.map(バリアント => {
        const 引数一覧 = バリアント.カラム一覧.map(
            カラム =>
                `    ${フィールド型の字面(カラムを分類する(シート, バリアント, カラム))} ${先頭大文字のプロパティ名(カラム.キー)}`,
        )
        const 引数部 = 引数一覧.length > 0 ? `(\n${引数一覧.join(',\n')}\n)` : '()'
        return `public sealed record ${バリアント.タグ}${引数部} : ${共用体名} {\n    public override string Type => "${バリアント.タグ}";\n}`
    })

    return 節を連ねる([
        {
            見出し: undefined,
            本体: `// [${シート.シート名}] ${シート.説明}\nusing System;\nusing System.Collections.Generic;`,
        },
        { 見出し: '列挙型 (Enum)', 本体: 列挙定義一覧.join('\n\n') },
        { 見出し: '値オブジェクト (Value Object)', 本体: 値オブジェクト型一覧.join('\n') },
        {
            見出し: '判別共用体',
            本体: `public abstract record ${共用体名} {\n    public abstract string Type { get; }\n}`,
        },
        { 見出し: 'バリアント型', 本体: バリアント型一覧.join('\n\n') },
    ])
}

function フィールド型の字面(分類: カラムの型分類): string {
    switch (分類.区分) {
        case '文字列':
            return 'string'
        case '数値':
            return 'double'
        case '真偽値':
            return 'bool'
        case 'インライン列挙':
            return 分類.列挙名
        case '値オブジェクト':
            return 分類.名前
    }
}

function 先頭大文字のプロパティ名(キー: string): string {
    const 識別子 = 識別子にする(キー)
    return 識別子.charAt(0).toUpperCase() + 識別子.slice(1)
}
