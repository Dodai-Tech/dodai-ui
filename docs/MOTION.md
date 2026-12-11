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

Decided, not open:
- Loader keyframes (spin, shimmer, comet...) are fixed loops in every toolkit; they are not transitions, so the design's motion does not drive them.
- Press squash and select pop exist only as `motion::react` API; gpui has no scale transform on an element, so no toolkit applies them.
- Bevy entry moves but does not fade: bevy_ui has no group opacity.
- Topcoat entry animation is the page-change fade only; replaying a CSS entry on every re-render would flicker.
- Bevy has no hard-shadow sink on hover.
