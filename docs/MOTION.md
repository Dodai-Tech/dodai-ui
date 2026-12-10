# Motion across the toolkits

One `Motion` per design (`theme.motion`: duration, easing, delay, entry, personality, travel,
pace) drives every toolkit. gpui is the reference; bevy and topcoat follow it.

| Behaviour | gpui | bevy | topcoat |
|---|---|---|---|
| State change (hover, press, selection colours) | `motion::smooth`: eased or spring by `travel`, paced | `colour_curve`: eased, or the spring step response (no overshoot) | CSS `transition` on `--dodai-motion`: `Motion::css_transition`, a spring becomes a sampled `linear()` |
| Switch thumb | `smooth_with` | `thumb_at`: eased or spring, as gpui | CSS transition (same var) |
| Hover lift | `Reactive::HoverLift` pose by personality (buttons, FAB; not on sink designs) | `lift_buttons`: the same `Reactions` spring on the button's `UiTransform` | `--dodai-btn-sink-y` = the same pose (buttons) |
| Press squash, select pop, focus glow | API only (`motion::react`); no component applies them | not applied | not applied |
| Entry (Fade, Rise, Drop, Slide) | opacity + offset, design duration and easing | offset only (no node opacity in bevy_ui), design duration and easing | none (`EntryScope` only wraps) |
| Reduced motion | `motion::reduce_motion()` | `ReduceMotion` resource (surfaces, thumbs, entries, page-in, lift) | `prefers-reduced-motion` zeroes `--dodai-motion` |
| Showcase Animation page | own page, same loop constants | shared model | shared model |

The showcase loops match: easing demos 2.8 s with the end held half of it, physics lanes 2.6 s,
one-shot mixins rest 0.9 s (`plot::cycle`, `plot::clip_time`, `MIXIN_REST`).

Open: bevy entry opacity (bevy_ui has no group opacity, so an entry moves but does not fade);
topcoat entry animation per component (only the page-change fade exists, by decision: replaying
a CSS entry on every re-render would flicker); bevy has no hard-shadow sink on hover.
