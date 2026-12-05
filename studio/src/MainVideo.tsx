import React from "react";
import {
  AbsoluteFill,
  Easing,
  Sequence,
  interpolate,
  spring,
  useCurrentFrame,
  useVideoConfig,
} from "remotion";
import props from "../props.json";

const CLAMP = {
  extrapolateLeft: "clamp" as const,
  extrapolateRight: "clamp" as const,
};

const SANS_STACK =
  '-apple-system, BlinkMacSystemFont, "Segoe UI", "Helvetica Neue", Arial, sans-serif';
const SERIF_STACK =
  'Georgia, "Times New Roman", "Palatino Linotype", serif';
const MONO_STACK =
  'ui-monospace, SFMono-Regular, Menlo, Consolas, "Liberation Mono", monospace';

interface Theme {
  bg: string;
  accent: string;
  ink: string;
  muted: string;
  hairline: string;
  surface: string;
}

/** Determine whether a #RGB or #RRGGBB hex color is perceptually light. */
function isLightHex(hex: string): boolean {
  const raw = hex.trim().replace(/^#/, "");
  const full =
    raw.length === 3
      ? raw
          .split("")
          .map((c) => c + c)
          .join("")
      : raw;
  if (!/^[0-9a-fA-F]{6}$/.test(full)) {
    return true;
  }
  const r = parseInt(full.slice(0, 2), 16) / 255;
  const g = parseInt(full.slice(2, 4), 16) / 255;
  const b = parseInt(full.slice(4, 6), 16) / 255;
  const lin = (c: number) =>
    c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
  const luminance = 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
  return luminance > 0.42;
}

function buildTheme(bg: string, accent: string): Theme {
  const light = isLightHex(bg);
  return {
    bg,
    accent,
    ink: light ? "#1F1B18" : "#F5F1EA",
    muted: light ? "rgba(31, 27, 24, 0.58)" : "rgba(245, 241, 234, 0.64)",
    hairline: light ? "rgba(31, 27, 24, 0.14)" : "rgba(245, 241, 234, 0.16)",
    surface: light ? "rgba(31, 27, 24, 0.035)" : "rgba(245, 241, 234, 0.05)",
  };
}

/** Smooth enter and exit opacity envelope for a scene. */
function sceneEnvelope(
  localFrame: number,
  duration: number,
  fadeIn = 10,
  fadeOut = 10
): number {
  const enter = interpolate(localFrame, [0, fadeIn], [0, 1], {
    ...CLAMP,
    easing: Easing.out(Easing.cubic),
  });
  if (fadeOut <= 0) {
    return enter;
  }
  const exit = interpolate(
    localFrame,
    [Math.max(fadeIn, duration - fadeOut), duration],
    [1, 0],
    {
      ...CLAMP,
      easing: Easing.in(Easing.cubic),
    }
  );
  return Math.min(enter, exit);
}

/** Masked upward reveal helper for clean editorial lines. */
const MaskedReveal: React.FC<{
  localFrame: number;
  delay?: number;
  duration?: number;
  distance?: number;
  children: React.ReactNode;
}> = ({ localFrame, delay = 0, duration = 18, distance = 36, children }) => {
  const progress = interpolate(localFrame, [delay, delay + duration], [0, 1], {
    ...CLAMP,
    easing: Easing.out(Easing.cubic),
  });
  const translateY = interpolate(progress, [0, 1], [distance, 0], CLAMP);

  return (
    <div style={{ overflow: "hidden" }}>
      <div
        style={{
          opacity: progress,
          transform: `translateY(${translateY}px)`,
        }}
      >
        {children}
      </div>
    </div>
  );
};

/** Scene 1: Vertical coffee-pour line + concentric ripple + hook headline. */
const SceneHook: React.FC<{ theme: Theme; duration: number }> = ({
  theme,
  duration,
}) => {
  const frame = useCurrentFrame();
  const opacity = sceneEnvelope(frame, duration, 8, 10);

  const pourHeight = interpolate(frame, [2, 26], [0, 230], {
    ...CLAMP,
    easing: Easing.out(Easing.cubic),
  });

  const ripple1 = interpolate(frame, [20, 58], [0, 1], {
    ...CLAMP,
    easing: Easing.out(Easing.quad),
  });
  const ripple2 = interpolate(frame, [28, 66], [0, 1], {
    ...CLAMP,
    easing: Easing.out(Easing.quad),
  });

  const r1Size = interpolate(ripple1, [0, 1], [16, 156], CLAMP);
  const r1Alpha = interpolate(ripple1, [0, 0.25, 1], [0, 0.55, 0], CLAMP);
  const r2Size = interpolate(ripple2, [0, 1], [16, 220], CLAMP);
  const r2Alpha = interpolate(ripple2, [0, 0.25, 1], [0, 0.35, 0], CLAMP);

  return (
    <AbsoluteFill
      style={{
        opacity,
        justifyContent: "center",
        alignItems: "center",
      }}
    >
      <div
        style={{
          display: "flex",
          flexDirection: "column",
          alignItems: "center",
          textAlign: "center",
          width: "100%",
        }}
      >
        {/* Pour line + ripple mark */}
        <div
          style={{
            position: "relative",
            width: 240,
            height: 280,
            display: "flex",
            justifyContent: "center",
            alignItems: "flex-end",
            marginBottom: 56,
          }}
        >
          <div
            style={{
              position: "absolute",
              top: 0,
              width: 2,
              height: pourHeight,
              backgroundColor: theme.accent,
              borderRadius: 1,
            }}
          />
          <div
            style={{
              position: "absolute",
              bottom: 42 - 5,
              width: 10,
              height: 10,
              borderRadius: "50%",
              backgroundColor: theme.accent,
              opacity: interpolate(frame, [18, 24], [0, 1], CLAMP),
            }}
          />
          <div
            style={{
              position: "absolute",
              bottom: 42 - r1Size / 2,
              width: r1Size,
              height: r1Size,
              borderRadius: "50%",
              border: `1.5px solid ${theme.accent}`,
              opacity: r1Alpha,
            }}
          />
          <div
            style={{
              position: "absolute",
              bottom: 42 - r2Size / 2,
              width: r2Size,
              height: r2Size,
              borderRadius: "50%",
              border: `1px solid ${theme.ink}`,
              opacity: r2Alpha,
            }}
          />
        </div>

        <MaskedReveal localFrame={frame} delay={24} duration={20} distance={42}>
          <h1
            style={{
              margin: 0,
              fontFamily: SERIF_STACK,
              fontWeight: 400,
              fontSize: 66,
              lineHeight: 1.24,
              letterSpacing: "-0.015em",
              color: theme.ink,
              maxWidth: 760,
            }}
          >
            Pagi dimulai dari satu cangkir.
          </h1>
        </MaskedReveal>
      </div>
    </AbsoluteFill>
  );
};

/** Scene 2: Channel identity reveal with props.title & props.subtitle. */
const SceneIdentity: React.FC<{
  theme: Theme;
  duration: number;
  title: string;
  subtitle: string;
}> = ({ theme, duration, title, subtitle }) => {
  const frame = useCurrentFrame();
  const { fps } = useVideoConfig();
  const opacity = sceneEnvelope(frame, duration, 10, 10);

  const ruleWidth = interpolate(frame, [20, 48], [0, 180], {
    ...CLAMP,
    easing: Easing.out(Easing.cubic),
  });

  const titleSpring = spring({
    frame: Math.max(0, frame - 8),
    fps,
    config: { damping: 20, stiffness: 110 },
  });
  const titleScale = interpolate(titleSpring, [0, 1], [0.97, 1], CLAMP);

  return (
    <AbsoluteFill
      style={{
        opacity,
        justifyContent: "center",
        alignItems: "center",
      }}
    >
      <div
        style={{
          display: "flex",
          flexDirection: "column",
          alignItems: "center",
          textAlign: "center",
          width: "100%",
        }}
      >
        <MaskedReveal localFrame={frame} delay={4} duration={14} distance={20}>
          <div
            style={{
              fontFamily: MONO_STACK,
              fontSize: 22,
              letterSpacing: "0.28em",
              color: theme.accent,
              textTransform: "uppercase",
              marginBottom: 34,
            }}
          >
            CHANNEL INTRO
          </div>
        </MaskedReveal>

        <MaskedReveal localFrame={frame} delay={10} duration={20} distance={54}>
          <h1
            style={{
              margin: 0,
              fontFamily: SANS_STACK,
              fontWeight: 700,
              fontSize: 108,
              lineHeight: 1.04,
              letterSpacing: "0.08em",
              color: theme.ink,
              transform: `scale(${titleScale})`,
              textTransform: "uppercase",
            }}
          >
            {title}
          </h1>
        </MaskedReveal>

        <div
          style={{
            width: ruleWidth,
            height: 2,
            backgroundColor: theme.accent,
            marginTop: 40,
            marginBottom: 40,
          }}
        />

        <MaskedReveal localFrame={frame} delay={28} duration={18} distance={26}>
          <p
            style={{
              margin: 0,
              fontFamily: SERIF_STACK,
              fontSize: 38,
              letterSpacing: "0.06em",
              color: theme.muted,
              fontWeight: 400,
            }}
          >
            {subtitle}
          </p>
        </MaskedReveal>
      </div>
    </AbsoluteFill>
  );
};

const PILLARS = [
  {
    num: "01",
    title: "Seduh Rumahan",
    desc: "Resep V60, tubruk, & manual brew simpel",
  },
  {
    num: "02",
    title: "Review Biji",
    desc: "Catatan rasa roastery lokal pilihan",
  },
  {
    num: "03",
    title: "Obrolan Ringan",
    desc: "Refleksi singkat teman mulai hari",
  },
];

/** Scene 3: 3 minimal typographic pillar rows with sequential active accent dot. */
const ScenePillars: React.FC<{ theme: Theme; duration: number }> = ({
  theme,
  duration,
}) => {
  const frame = useCurrentFrame();
  const opacity = sceneEnvelope(frame, duration, 10, 10);

  return (
    <AbsoluteFill
      style={{
        opacity,
        justifyContent: "center",
      }}
    >
      <div style={{ width: "100%" }}>
        <MaskedReveal localFrame={frame} delay={2} duration={14} distance={18}>
          <div
            style={{
              fontFamily: MONO_STACK,
              fontSize: 21,
              letterSpacing: "0.24em",
              color: theme.muted,
              textTransform: "uppercase",
              marginBottom: 48,
            }}
          >
            YANG AKAN KAMU TEMUKAN
          </div>
        </MaskedReveal>

        <div style={{ borderTop: `1px solid ${theme.hairline}` }}>
          {PILLARS.map((item, idx) => {
            const enterDelay = 8 + idx * 14;
            const itemProgress = interpolate(
              frame,
              [enterDelay, enterDelay + 18],
              [0, 1],
              { ...CLAMP, easing: Easing.out(Easing.cubic) }
            );
            const slideY = interpolate(itemProgress, [0, 1], [28, 0], CLAMP);

            const activeStart = 20 + idx * 28;
            const activeEnd = activeStart + 28;
            const isHighlighted =
              frame >= activeStart &&
              (idx === PILLARS.length - 1
                ? frame <= duration - 12
                : frame < activeEnd);

            const dotOpacity = interpolate(
              frame,
              [activeStart, activeStart + 6],
              [0.2, 1],
              CLAMP
            );

            return (
              <div
                key={item.num}
                style={{
                  borderBottom: `1px solid ${theme.hairline}`,
                  paddingTop: 44,
                  paddingBottom: 44,
                  opacity: itemProgress,
                  transform: `translateY(${slideY}px)`,
                  display: "flex",
                  alignItems: "flex-start",
                  justifyContent: "space-between",
                  gap: 28,
                }}
              >
                <div
                  style={{
                    display: "flex",
                    alignItems: "baseline",
                    gap: 32,
                  }}
                >
                  <span
                    style={{
                      fontFamily: MONO_STACK,
                      fontSize: 24,
                      color: isHighlighted ? theme.accent : theme.muted,
                      letterSpacing: "0.08em",
                      minWidth: 44,
                    }}
                  >
                    {item.num}
                  </span>
                  <div>
                    <div
                      style={{
                        fontFamily: SANS_STACK,
                        fontSize: 48,
                        fontWeight: 600,
                        letterSpacing: "-0.015em",
                        color: theme.ink,
                        marginBottom: 10,
                      }}
                    >
                      {item.title}
                    </div>
                    <div
                      style={{
                        fontFamily: SANS_STACK,
                        fontSize: 29,
                        lineHeight: 1.4,
                        color: theme.muted,
                        fontWeight: 400,
                      }}
                    >
                      {item.desc}
                    </div>
                  </div>
                </div>

                <div
                  style={{
                    width: 12,
                    height: 12,
                    borderRadius: "50%",
                    marginTop: 20,
                    backgroundColor: isHighlighted
                      ? theme.accent
                      : theme.hairline,
                    opacity: isHighlighted ? dotOpacity : 1,
                    flexShrink: 0,
                  }}
                />
              </div>
            );
          })}
        </div>
      </div>
    </AbsoluteFill>
  );
};

/** Scene 4: Minimal line-art cup & saucer + drifting steam + calm quote. */
const SceneAtmosphere: React.FC<{ theme: Theme; duration: number }> = ({
  theme,
  duration,
}) => {
  const frame = useCurrentFrame();
  const opacity = sceneEnvelope(frame, duration, 10, 10);

  const cupDraw = interpolate(frame, [4, 34], [0, 1], {
    ...CLAMP,
    easing: Easing.out(Easing.cubic),
  });
  const saucerDraw = interpolate(frame, [14, 40], [0, 1], {
    ...CLAMP,
    easing: Easing.out(Easing.cubic),
  });

  const cupDashOffset = interpolate(cupDraw, [0, 1], [100, 0], CLAMP);
  const saucerDashOffset = interpolate(saucerDraw, [0, 1], [100, 0], CLAMP);

  const steamBase = interpolate(frame, [24, 46], [0, 1], CLAMP);
  const steamOffset = (idx: number) => {
    const drift = interpolate(
      frame,
      [20 + idx * 6, duration],
      [0, -14 - idx * 3],
      CLAMP
    );
    const sway = Math.sin((frame + idx * 14) / 14) * 3;
    return { drift, sway };
  };

  return (
    <AbsoluteFill
      style={{
        opacity,
        justifyContent: "center",
        alignItems: "center",
      }}
    >
      <div
        style={{
          display: "flex",
          flexDirection: "column",
          alignItems: "center",
          textAlign: "center",
        }}
      >
        <svg
          width="320"
          height="260"
          viewBox="0 0 240 200"
          fill="none"
          style={{ marginBottom: 44 }}
        >
          {/* Rising steam curves */}
          {[96, 120, 144].map((x, idx) => {
            const { drift, sway } = steamOffset(idx);
            const h = idx === 1 ? 38 : 30;
            return (
              <path
                key={x}
                d={`M ${x} 74 Q ${x - 7} ${74 - h * 0.5} ${x + 3} ${74 - h}`}
                stroke={theme.accent}
                strokeWidth="2.4"
                strokeLinecap="round"
                opacity={steamBase * (idx === 1 ? 0.85 : 0.6)}
                transform={`translate(${sway} ${drift})`}
              />
            );
          })}

          {/* Minimal cup body */}
          <path
            d="M 68 92 L 172 92 L 162 146 Q 158 164 120 164 Q 82 164 78 146 Z"
            stroke={theme.ink}
            strokeWidth="2.8"
            strokeLinejoin="round"
            strokeLinecap="round"
            pathLength={100}
            strokeDasharray="100"
            strokeDashoffset={cupDashOffset}
          />

          {/* Cup handle */}
          <path
            d="M 171 102 C 194 102 194 134 166 134"
            stroke={theme.ink}
            strokeWidth="2.8"
            strokeLinecap="round"
            pathLength={100}
            strokeDasharray="100"
            strokeDashoffset={cupDashOffset}
          />

          {/* Saucer */}
          <path
            d="M 38 176 Q 120 190 202 176"
            stroke={theme.accent}
            strokeWidth="2.6"
            strokeLinecap="round"
            pathLength={100}
            strokeDasharray="100"
            strokeDashoffset={saucerDashOffset}
          />
        </svg>

        <MaskedReveal localFrame={frame} delay={20} duration={20} distance={34}>
          <p
            style={{
              margin: 0,
              fontFamily: SERIF_STACK,
              fontStyle: "italic",
              fontSize: 54,
              lineHeight: 1.32,
              color: theme.ink,
              maxWidth: 740,
            }}
          >
            “Pelan sebentar sebelum hari ramai.”
          </p>
        </MaskedReveal>
      </div>
    </AbsoluteFill>
  );
};

/** Scene 5: Outro / CTA with line monogram, channel mark, and bordered pill. */
const SceneOutro: React.FC<{
  theme: Theme;
  duration: number;
  title: string;
}> = ({ theme, duration, title }) => {
  const frame = useCurrentFrame();
  const { fps } = useVideoConfig();
  const opacity = sceneEnvelope(frame, duration, 10, 0);

  const badgeSpring = spring({
    frame: Math.max(0, frame - 6),
    fps,
    config: { damping: 18, stiffness: 120 },
  });
  const badgeScale = interpolate(badgeSpring, [0, 1], [0.9, 1], CLAMP);

  const ruleWidth = interpolate(frame, [16, 38], [0, 120], {
    ...CLAMP,
    easing: Easing.out(Easing.cubic),
  });

  const ctaProgress = interpolate(frame, [24, 42], [0, 1], {
    ...CLAMP,
    easing: Easing.out(Easing.cubic),
  });
  const ctaY = interpolate(ctaProgress, [0, 1], [22, 0], CLAMP);

  return (
    <AbsoluteFill
      style={{
        opacity,
        justifyContent: "center",
        alignItems: "center",
      }}
    >
      <div
        style={{
          display: "flex",
          flexDirection: "column",
          alignItems: "center",
          textAlign: "center",
          width: "100%",
        }}
      >
        {/* Minimal cup/bean line monogram */}
        <div
          style={{
            width: 104,
            height: 104,
            borderRadius: "50%",
            border: `1.5px solid ${theme.hairline}`,
            backgroundColor: theme.surface,
            display: "flex",
            justifyContent: "center",
            alignItems: "center",
            marginBottom: 42,
            transform: `scale(${badgeScale})`,
          }}
        >
          <svg width="46" height="46" viewBox="0 0 48 48" fill="none">
            <ellipse
              cx="24"
              cy="24"
              rx="13"
              ry="17"
              transform="rotate(-22 24 24)"
              stroke={theme.accent}
              strokeWidth="2.4"
            />
            <path
              d="M 19 10 C 26 19 22 29 29 38"
              stroke={theme.ink}
              strokeWidth="2.2"
              strokeLinecap="round"
            />
          </svg>
        </div>

        <MaskedReveal localFrame={frame} delay={10} duration={18} distance={36}>
          <h2
            style={{
              margin: 0,
              fontFamily: SANS_STACK,
              fontWeight: 700,
              fontSize: 76,
              letterSpacing: "0.1em",
              color: theme.ink,
              textTransform: "uppercase",
            }}
          >
            {title}
          </h2>
        </MaskedReveal>

        <div
          style={{
            width: ruleWidth,
            height: 1.5,
            backgroundColor: theme.hairline,
            marginTop: 34,
            marginBottom: 38,
          }}
        />

        <div
          style={{
            opacity: ctaProgress,
            transform: `translateY(${ctaY}px)`,
            border: `1.5px solid ${theme.accent}`,
            backgroundColor: theme.surface,
            borderRadius: 999,
            padding: "22px 44px",
            marginBottom: 28,
          }}
        >
          <span
            style={{
              fontFamily: SANS_STACK,
              fontSize: 30,
              fontWeight: 500,
              letterSpacing: "0.01em",
              color: theme.ink,
            }}
          >
            Follow untuk teman seduh tiap pagi
          </span>
        </div>

        <div
          style={{
            opacity: ctaProgress,
            fontFamily: MONO_STACK,
            fontSize: 23,
            letterSpacing: "0.14em",
            color: theme.muted,
          }}
        >
          @kopipagi
        </div>
      </div>
    </AbsoluteFill>
  );
};

export const MainVideo: React.FC = () => {
  const frame = useCurrentFrame();
  const { durationInFrames } = useVideoConfig();

  const title = props.title || "KOPI PAGI";
  const subtitle = props.subtitle || "Ritual · Rasa · Cerita";
  const theme = buildTheme(
    props.bgColor || "#F5F1EA",
    props.accentColor || "#9A5B36"
  );

  // Proportional scene boundaries (450f @ 15s -> 0, 76, 166, 288, 374, 450)
  const s1End = Math.round(durationInFrames * 0.17);
  const s2End = Math.round(durationInFrames * 0.37);
  const s3End = Math.round(durationInFrames * 0.64);
  const s4End = Math.round(durationInFrames * 0.83);

  const scenes = [
    { start: 0, end: s1End },
    { start: s1End, end: s2End },
    { start: s2End, end: s3End },
    { start: s3End, end: s4End },
    { start: s4End, end: durationInFrames },
  ];

  const activeSceneIdx = Math.max(
    0,
    scenes.findIndex((s) => frame >= s.start && frame < s.end)
  );
  const sceneLabel = `0${(frame >= s4End ? 4 : activeSceneIdx) + 1} / 05`;

  const progressRatio = interpolate(
    frame,
    [0, Math.max(1, durationInFrames - 1)],
    [0, 1],
    CLAMP
  );

  return (
    <AbsoluteFill
      style={{
        backgroundColor: theme.bg,
        color: theme.ink,
        fontFamily: SANS_STACK,
      }}
    >
      {/* Safe-zone framed editorial container for 9:16 Reels/TikTok */}
      <AbsoluteFill
        style={{
          paddingTop: 140,
          paddingBottom: 260,
          paddingLeft: 88,
          paddingRight: 88,
          display: "flex",
          flexDirection: "column",
        }}
      >
        {/* Persistent understated editorial header */}
        <div style={{ width: "100%", flexShrink: 0 }}>
          <div
            style={{
              display: "flex",
              justifyContent: "space-between",
              alignItems: "center",
              fontFamily: MONO_STACK,
              fontSize: 22,
              letterSpacing: "0.18em",
              color: theme.muted,
              marginBottom: 18,
            }}
          >
            <span>06:00 AM</span>
            <span>{sceneLabel}</span>
          </div>
          <div
            style={{
              width: "100%",
              height: 2,
              backgroundColor: theme.hairline,
              position: "relative",
              overflow: "hidden",
            }}
          >
            <div
              style={{
                width: `${progressRatio * 100}%`,
                height: "100%",
                backgroundColor: theme.accent,
              }}
            />
          </div>
        </div>

        {/* Main stage */}
        <div style={{ position: "relative", flex: 1, width: "100%" }}>
          <Sequence from={scenes[0].start} durationInFrames={scenes[0].end - scenes[0].start}>
            <SceneHook theme={theme} duration={scenes[0].end - scenes[0].start} />
          </Sequence>

          <Sequence from={scenes[1].start} durationInFrames={scenes[1].end - scenes[1].start}>
            <SceneIdentity
              theme={theme}
              duration={scenes[1].end - scenes[1].start}
              title={title}
              subtitle={subtitle}
            />
          </Sequence>

          <Sequence from={scenes[2].start} durationInFrames={scenes[2].end - scenes[2].start}>
            <ScenePillars
              theme={theme}
              duration={scenes[2].end - scenes[2].start}
            />
          </Sequence>

          <Sequence from={scenes[3].start} durationInFrames={scenes[3].end - scenes[3].start}>
            <SceneAtmosphere
              theme={theme}
              duration={scenes[3].end - scenes[3].start}
            />
          </Sequence>

          <Sequence from={scenes[4].start} durationInFrames={scenes[4].end - scenes[4].start}>
            <SceneOutro
              theme={theme}
              duration={scenes[4].end - scenes[4].start}
              title={title}
            />
          </Sequence>
        </div>
      </AbsoluteFill>
    </AbsoluteFill>
  );
};
