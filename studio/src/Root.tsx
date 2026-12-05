import React from "react";
import { Composition } from "remotion";
import { MainVideo } from "./MainVideo";
import props from "../props.json";

export const RemotionRoot: React.FC = () => {
  const fps = 30;
  const durationInFrames = Math.max(30, Math.round((props.durationSec || 5) * fps));
  return (
    <Composition
      id="MainVideo"
      component={MainVideo}
      durationInFrames={durationInFrames}
      fps={fps}
      width={props.width || 1280}
      height={props.height || 720}
    />
  );
};
