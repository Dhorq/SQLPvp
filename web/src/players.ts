import type { Game } from '@/useGame'

const RIVALS = ['var(--foe)', 'var(--foe-2)', 'var(--foe-3)', 'var(--foe-4)']

/** Merah selalu kamu. Lawan mendapat warna sesuai urutan masuk. */
export function playerColor(game: Game, index: number) {
  if (index === game.you) return 'var(--you)'
  return RIVALS[index < game.you ? index : index - 1] ?? RIVALS[0]
}

/** Urutan pemain untuk ditampilkan: kamu paling depan. */
export function youFirst(game: Game) {
  const all = game.players.map((_, i) => i)
  return [game.you, ...all.filter((i) => i !== game.you)]
}
