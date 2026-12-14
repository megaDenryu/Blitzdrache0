import type { 仕様データの素データ } from '../../../生成/仕様編集.ts'
import { 共用体名を変更するコマンド } from '../編集モデル/コマンド/共用体名を変更するコマンド.ts'
import { 素データの操作へ包む } from '../編集モデル/コマンド/ファイルコマンド.ts'
import { シートを探す } from './シートを探す.ts'
import type { 欄の指定 } from './欄の指定.ts'

// 共用体名の欄とは、シート1枚の判別共用体名の欄の指定である。変更先の行には、この欄の値そのものを使う(同じ欄を相手が書き換えたときだけ食い違うため)。
export class 共用体名の欄 implements 欄の指定 {
    readonly 鍵: string
    readonly 呼び名 = '判別共用体名'

    constructor(private readonly シート識別子: string) {
        this.鍵 = `${シート識別子}/共用体名`
    }

    行を読む(ファイル: 仕様データの素データ): string | undefined {
        return シートを探す(ファイル, this.シート識別子)?.unionName
    }

    値を読む(ファイル: 仕様データの素データ): string {
        return this.行を読む(ファイル) ?? ''
    }

    // シートの識別子だけで指すため、位置は動かない。
    位置が動くか(): boolean {
        return false
    }

    文を当てる(ファイル: 仕様データの素データ, 文: string): 仕様データの素データ {
        return 素データの操作へ包む(new 共用体名を変更するコマンド(this.シート識別子, 文))(ファイル)
    }
}
