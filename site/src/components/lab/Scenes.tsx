"use client";

import Image from "next/image";
import { useEffect, useRef, useState } from "react";
import { Button } from "../Button";
import { CopyButton } from "../CopyButton";
import { Screens, shots } from "../Screens";
import { Window } from "../Window";
import { CoreLanes } from "./CoreLanes";
import { Paging } from "./Paging";
import { Pinned, seg } from "./Pinned";
import { Syscall } from "./Syscall";

export function RingsScene() {
  return (
    <Pinned id="rings" vh={380} tone="pink" eyebrow="0x0000_7fff_ffff_e000 / protection" title="Ring 3 asks. Ring 0 decides.">
      {(p) => <Syscall p={p} />}
    </Pinned>
  );
}

export function PagingScene() {
  return (
    <Pinned id="paging" vh={460} tone="cyan" eyebrow="0x0000_7fff_ffff_ffff / memory" title="Walk a virtual address through the page tables.">
      {(p) => <Paging p={p} />}
    </Pinned>
  );
}

export function CoresScene() {
  return (
    <Pinned id="cores" vh={340} tone="amber" eyebrow="0xffff_8000_0000_0000 / cores" title="More cores, less waiting.">
      {(p) => <CoreLanes p={p} />}
    </Pinned>
  );
}

