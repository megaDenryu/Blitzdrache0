import type { 仕様データの素データ } from '../../../生成/仕様編集.ts'
import { シート名を変更するコマンド } from '../編集モデル/コマンド/シート名を変更するコマンド.ts'
import { 素データの操作へ包む } from '../編集モデル/コマンド/ファイルコマンド.ts'
import { シートを探す } from './シートを探す.ts'
import type { 欄の指定 } from './欄の指定.ts'

// シート名の欄とは、シート1枚の名前の欄の指定である。変更先の行には、この欄の値そのものを使う。
// 空の名前で確定したときは、移植元と同じく「シート 位置」の名前にする(タブが空になって押せなくなるのを防ぐため)。
export class シート名の欄 implements 欄の指定 {
    readonly 鍵: string
    readonly 呼び名 = 'シートの名前'

    constructor(private readonly シート識別子: string) {
        this.鍵 = `${シート識別子}/シート名`
    }

    行を読む(ファイル: 仕様データの素データ): string | undefined {
        return シートを探す(ファイル, this.シート識別子)?.name
    }

    値を読む(ファイル: 仕様データの素データ): string {
        return this.行を読む(ファイル) ?? ''
    }

    // シートの識別子だけで指すため、位置は動かない。
    位置が動くか(): boolean {
        return false
    }

    文を当てる(ファイル: 仕様データの素データ, 文: string): 仕様データの素データ {
        const 位置 = ファイル.findIndex((シート) => シート.id === this.シート識別子)
        const 新しい名前 = 文.trim() === '' ? `シート ${位置 + 1}` : 文.trim()
        return 素データの操作へ包む(new シート名を変更するコマンド(this.シート識別子, 新しい名前))(ファイル)
    }
}
