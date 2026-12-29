import type { Game } from '@/useGame'

const RIVALS = ['var(--foe)', 'var(--foe-2)', 'var(--foe-3)', 'var(--foe-4)']

/** Merah selalu kamu, atau timmu di ronde tim. Lawan mendapat warna sesuai urutan masuk. */
export function playerColor(game: Game, index: number) {
  if (game.teams) return sideColor(game, game.players[index]?.side)
  if (index === game.you) return 'var(--you)'
  return RIVALS[index < game.you ? index : index - 1] ?? RIVALS[0]
}

export function sideColor(game: Game, side: number) {
  return side === game.players[game.you].side ? 'var(--you)' : 'var(--foe)'
}

/** Urutan pemain untuk ditampilkan: kamu paling depan. */
export function youFirst(game: Game) {
  const all = game.players.map((_, i) => i)
  return [game.you, ...all.filter((i) => i !== game.you)]
}

/** Urutan tim untuk ditampilkan: timmu paling depan. */
export function yourTeamFirst(game: Game) {
  const mine = game.players[game.you].side
  return [mine, 1 - mine]
}

export function teamMembers(game: Game, side: number) {
  return youFirst(game).filter((i) => game.players[i].side === side)
}
