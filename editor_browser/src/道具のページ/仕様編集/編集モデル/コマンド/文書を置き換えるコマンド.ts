import type { 仕様文書 } from '../仕様文書.ts'
import type { I文書コマンド } from './文書コマンド.ts'

// 検査済みの文書で、いまの文書を丸ごと置き換えるコマンド。JSON の読み込みが使う。
export class 文書を置き換えるコマンド implements I文書コマンド {
    constructor(readonly 新しい文書: 仕様文書) {}

    適用する(): 仕様文書 {
        return this.新しい文書
    }
}
