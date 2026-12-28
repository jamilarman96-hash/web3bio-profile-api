"use client";

import { useState, type CSSProperties } from "react";

const identities = [
  {
    id: "ens",
    label: "ENS",
    handle: "Your ENS name",
    short: "ETH",
    color: "#6e7ef5",
  },
  {
    id: "farcaster",
    label: "Farcaster",
    handle: "Your Farcaster ID",
    short: "FC",
    color: "#7b5cff",
  },
  {
    id: "lens",
    label: "Lens",
    handle: "Your Lens handle",
    short: "LENS",
    color: "#66b875",
  },
  {
    id: "base",
    label: "Basenames",
    handle: "Your Base name",
    short: "BASE",
    color: "#3a73d8",
  },
  {
    id: "ethereum-1",
    label: "Ethereum Mainnet",
    handle: "0x3f22...8a05",
    address: "0x3f22bc806632c38936c2f2b58c38094d946d8a05",
    short: "ETH",
    color: "#627eea",
  },
  {
    id: "ethereum-2",
    label: "Ethereum Mainnet",
    handle: "0x9772...fd5e",
    address: "0x97728b1679ed5822a7c21f1133e1b14a3fb6fd5e",
    short: "ETH",
    color: "#627eea",
  },
];

export default function IdentityGraph() {
  const [active, setActive] = useState(identities[0]);

  return (
    <section className="identity-graph-showcase" aria-label="Identity graph visualization">
      <div className="identity-graph-toolbar">
        <div>
          <span className="identity-graph-eyebrow">UNIFIED IDENTITY</span>
          <h3>Abduljamil&apos;s Web3 identity</h3>
        </div>
        <div className="identity-graph-status">
          <span />
          {identities.length} identities connected
        </div>
      </div>

      <div className="identity-graph-stage">
        <svg
          className="identity-graph-lines"
          viewBox="0 0 760 430"
          preserveAspectRatio="none"
          aria-hidden="true"
        >
          <path d="M380 215 C305 215 290 104 170 104" />
          <path d="M380 215 C450 215 470 104 590 104" />
          <path d="M380 215 C305 215 290 326 170 326" />
          <path d="M380 215 C450 215 470 326 590 326" />
          <path d="M380 215 C380 150 380 125 380 52" />
          <path d="M380 215 C380 280 380 310 380 378" />
        </svg>

        <div className="identity-graph-center">
          <div className="identity-avatar">AJ</div>
          <strong>Abduljamil</strong>
          <span>{active.label} selected</span>
        </div>

        {identities.map((identity, index) => (
          <button
            type="button"
            key={identity.id}
            className={`identity-graph-node identity-graph-node-${index + 1} ${
              active.id === identity.id ? "is-active" : ""
            }`}
            style={{ "--node-color": identity.color } as CSSProperties}
            onClick={() => setActive(identity)}
            aria-pressed={active.id === identity.id}
            title={identity.address ?? identity.handle}
            aria-label={`${identity.label}: ${identity.address ?? identity.handle}`}
          >
            <span className="identity-node-icon">{identity.short}</span>
            <span className="identity-node-copy">
              <small>{identity.label}</small>
              <strong>{identity.handle}</strong>
            </span>
          </button>
        ))}
      </div>
    </section>
  );
}
