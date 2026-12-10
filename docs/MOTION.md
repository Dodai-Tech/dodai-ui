# Motion across the toolkits

One `Motion` per design (`theme.motion`: duration, easing, delay, entry, personality, travel,
pace) drives every toolkit. gpui is the reference; bevy and topcoat follow it.

| Behaviour | gpui | bevy | topcoat |
|---|---|---|---|
| State change (hover, press, selection colours) | `motion::smooth`: eased or spring by `travel`, paced | `smooth_surfaces`: eased over the duration (spring travel not yet followed) | CSS `transition` on `--dodai-motion`: `Motion::css_transition`, a spring becomes a sampled `linear()` |
| Switch thumb | `smooth_with` | `thumb_at`: eased or spring, as gpui | CSS transition (same var) |
| Hover lift | `Reactive::HoverLift` pose by personality (not on sink designs) | none | `--dodai-btn-sink-y` = the same pose (buttons) |
| Press squash, select pop, focus glow | `Reactive::*` | none | none |
| Entry (Fade, Rise, Drop, Slide) | opacity + offset, design duration and easing | offset only (no node opacity in bevy_ui), design duration and easing | none (`EntryScope` only wraps) |
| Reduced motion | `motion::reduce_motion()` | none | `prefers-reduced-motion` zeroes `--dodai-motion` |
| Showcase Animation page | own page, same loop constants | shared model | shared model |

The showcase loops match: easing demos 2.8 s with the end held half of it, physics lanes 2.6 s,
one-shot mixins rest 0.9 s (`plot::cycle`, `plot::clip_time`, `MIXIN_REST`).

Open: bevy surface colours on spring travel, bevy entry opacity, the reactive mixins and
reduced motion in bevy, entry animation in topcoat.
