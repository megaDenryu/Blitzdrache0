import type { 仕様データの素データ } from '../../../生成/仕様編集.ts'
import { セル値を変更するコマンド } from '../編集モデル/コマンド/セル値を変更するコマンド.ts'
import { 素データの操作へ包む } from '../編集モデル/コマンド/ファイルコマンド.ts'
import type { バリアントの位置 } from '../操作/バリアントの位置.ts'
import { バリアントを探す, 行のコピーを取る } from '../操作/対象のコピー.ts'
import { バリアントの位置が詰まるか, type 消した要素 } from '../ページの状態/消した要素.ts'
import type { 欄の指定 } from './欄の指定.ts'

// セルの欄とは、データの表のセル1つを、シートの識別子・バリアントの位置・行の位置・カラムのキーで指す欄の指定である。
// 変更先の行は、バリアントの見分けと、そのセルが属する表の1行である。行は識別子を持たないため、位置と下書きの行のコピーで指す。
// そのバリアントのカラムにキーが無くなったセルは、変更先が無い。行があっても、行を読むは undefined を返す(相手がカラムのキーを変えるか消したとき、打っていた文を変更先の無くなった下書きとして見せるため)。
export class セルの欄 implements 欄の指定 {
    readonly 鍵: string
    readonly 呼び名: string
    private readonly 位置: バリアントの位置

    constructor(
        private readonly シート識別子: string,
        private readonly バリアント位置: number,
        private readonly 行位置: number,
        private readonly キー: string,
    ) {
        this.位置 = { シート識別子, バリアント位置 }
        this.鍵 = `${シート識別子}/セル/${バリアント位置}/${行位置}/${キー}`
        this.呼び名 = `カラム「${キー}」のセル`
    }

    行を読む(ファイル: 仕様データの素データ): unknown {
        const カラムがあるか = バリアントを探す(ファイル, this.位置)?.columns.some((カラム) => カラム.key === this.キー) ?? false
        return カラムがあるか ? 行のコピーを取る(ファイル, this.位置, this.行位置) : undefined
    }

    値を読む(ファイル: 仕様データの素データ): string {
        return バリアントを探す(ファイル, this.位置)?.rows[this.行位置]?.[this.キー] ?? ''
    }

    位置が動くか(消した: 消した要素): boolean {
        if (消した.種類 === '行') {
            return 消した.シート識別子 === this.シート識別子 && 消した.バリアント位置 === this.バリアント位置 && 消した.行位置 <= this.行位置
        }
        return バリアントの位置が詰まるか(消した, this.シート識別子, this.バリアント位置)
    }

    文を当てる(ファイル: 仕様データの素データ, 文: string): 仕様データの素データ {
        const コマンド = new セル値を変更するコマンド(this.シート識別子, this.バリアント位置, this.行位置, this.キー, 文)
        return 素データの操作へ包む(コマンド)(ファイル)
    }
}
