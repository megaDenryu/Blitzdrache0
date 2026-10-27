import type { 仕様データの素データ } from '../../../生成/仕様編集.ts'
import type { バリアントの位置 } from '../操作/バリアントの位置.ts'
import { バリアントタグを変更するコマンド } from '../編集モデル/コマンド/バリアントタグを変更するコマンド.ts'
import { 素データの操作へ包む } from '../編集モデル/コマンド/文書コマンド.ts'
import { シートを探す } from './シートを探す.ts'
import type { 欄の指定 } from './欄の指定.ts'

// バリアントタグの欄とは、バリアント1つのタグの欄の指定である。宛先の行には、この欄の値そのものを使う。
export class バリアントタグの欄 implements 欄の指定 {
    readonly 鍵: string

    constructor(private readonly 位置: バリアントの位置) {
        this.鍵 = `${位置.シート識別子}/タグ/${位置.バリアント位置}`
    }

    行を読む(文書: 仕様データの素データ): string | undefined {
        return シートを探す(文書, this.位置.シート識別子)?.variants[this.位置.バリアント位置]?.tag
    }

    値を読む(文書: 仕様データの素データ): string {
        return this.行を読む(文書) ?? ''
    }

    文を当てる(文書: 仕様データの素データ, 文: string): 仕様データの素データ {
        return 素データの操作へ包む(new バリアントタグを変更するコマンド(this.位置.シート識別子, this.位置.バリアント位置, 文))(文書)
    }
}
