import React from "react";
import { AbsoluteFill, interpolate, spring, useCurrentFrame, useVideoConfig } from "remotion";
import props from "../props.json";

export const MainVideo: React.FC = () => {
  const frame = useCurrentFrame();
  const { fps } = useVideoConfig();

  const scale = spring({ frame, fps, config: { damping: 14, stiffness: 120 } });
  const subtitleOpacity = interpolate(frame, [20, 45], [0, 1], { extrapolateRight: "clamp" });

  return (
    <AbsoluteFill
      style={{
        backgroundColor: props.bgColor || "#141210",
        justifyContent: "center",
        alignItems: "center",
        fontFamily: "system-ui, -apple-system, sans-serif",
        color: "#f4efe6",
        padding: 48,
      }}
    >
      <div style={{ textAlign: "center", transform: `scale(${scale})` }}>
        <h1 style={{ fontSize: 68, margin: 0, fontWeight: 800, letterSpacing: "-0.02em" }}>
          {props.title || "sayakanremotion Studio"}
        </h1>
        <p
          style={{
            fontSize: 28,
            color: props.accentColor || "#e87b52",
            marginTop: 16,
            opacity: subtitleOpacity,
          }}
        >
          {props.subtitle || "Remotion + Multi-AI · Created by justadnan"}
        </p>
      </div>
    </AbsoluteFill>
  );
};
