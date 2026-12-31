import { useState } from "react";
import { pinLock, type PinStatus, type PrivacyPage } from "../../api";
import "../../settings/settings.css";
import { icons } from "../../shell/icons";
import { BoneBox, LoadingScreen } from "../../shell/Loading";
import { Tag } from "../../shell/Tag";
import { AliasesCard } from "./AliasesCard";
import { IncognitoCard } from "./IncognitoCard";
import { PinCard, ThreatModel } from "./PinCard";
import { PrivacyDialogs, type Open } from "./PrivacyDialogs";
import { PrivateModeCard } from "./PrivateModeCard";
import "./privacy.css";
import { NEW_RULE, toInput } from "./rules";
import { NeverRecordedCard, RulesCard } from "./RulesCard";
import { useAskedRule } from "./useAskedRule";
import { usePrivacy } from "./usePrivacy";

type Show = (open: Open) => void;

const addRule = (show: Show, rule = NEW_RULE) => {
  show({ box: "rule", editing: { id: null, rule } });
};

/** The screen while the rules are behind the PIN. */
function Locked({ show }: { show: Show }) {
  return (
    <section className="card privacy-locked" aria-label="Locked">
      <span className="privacy-lock">{icons.privacy}</span>
      <div>
        <h2>The rules are hidden</h2>
        <p className="settings-note">
          Enter the PIN to see or change them. Adding a rule never needs it:
          more private is always allowed.
        </p>
      </div>
      <div className="settings-inline">
        <button
          type="button"
          className="control primary"
          onClick={() => {
            show({ box: "unlock" });
          }}
        >
          Enter PIN
        </button>
        <button
          type="button"
          className="control"
          onClick={() => {
            addRule(show);
          }}
        >
          Add a rule
        </button>
        <button
          type="button"
          className="control"
          onClick={() => {
            show({ box: "reset" });
          }}
        >
          Forgot it? Reset…
        </button>
      </div>
    </section>
  );
}

function Unlocked(props: {
  page: PrivacyPage;
  pin: PinStatus;
  show: Show;
  reload: () => void;
}) {
  const { page, pin, show, reload } = props;
  return (
    <>
      <RulesCard
        rules={page.rules}
        onAdd={() => {
          addRule(show);
        }}
        onEdit={(r) => {
          show({ box: "rule", editing: { id: r.id, rule: toInput(r) } });
        }}
        onDelete={(rule) => {
          show({ box: "delete", rule });
        }}
      />
      <div className="privacy-pair">
        <AliasesCard aliases={page.aliases} onChanged={reload} />
        <NeverRecordedCard
          rules={page.rules}
          onAdd={() => {
            addRule(show, { ...NEW_RULE, match_type: "app", level: "ignore" });
          }}
          onDelete={(rule) => {
            show({ box: "delete", rule });
          }}
        />
      </div>
      <div className="privacy-pair">
        <IncognitoCard />
        <PinCard
          status={pin}
          onStep={(box) => {
            show({ box });
          }}
          onChanged={reload}
        />
      </div>
    </>
  );
}

function Header({ pin, onLock }: { pin: PinStatus; onLock: () => void }) {
  return (
    <header className="topbar">
      <div className="topbar-title">
        <h1>Privacy</h1>
        <div className="topbar-sub">Rules apply before anything is stored</div>
      </div>
      {pin.has_pin && pin.unlocked && (
        <div className="topbar-controls privacy-unlocked">
          <Tag>Unlocked · locks after 5 min without use</Tag>
          <button type="button" className="control" onClick={onLock}>
            Lock now
          </button>
        </div>
      )}
    </header>
  );
}

/** Settings of what is recorded under which name (SPEC §9.6). */
export function PrivacyScreen() {
  const { pin, page, error, reload } = usePrivacy();
  const [open, setOpen] = useState<Open | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const giveUp = useAskedRule(page, reload, setOpen);
  if (pin === null || page === null)
    return (
      <LoadingScreen title="Privacy" error={error}>
        <BoneBox height={48} />
        <BoneBox height={280} />
      </LoadingScreen>
    );
  const close = () => {
    setOpen(null);
  };
  return (
    <>
      <Header
        pin={pin}
        onLock={() => {
          void pinLock().then(reload);
        }}
      />
      {error && <p className="error">{error}</p>}
      {note && <p className="settings-note privacy-note">{note}</p>}
      {page.locked && <Locked show={setOpen} />}
      <PrivateModeCard />
      {!page.locked && (
        <Unlocked page={page} pin={pin} show={setOpen} reload={reload} />
      )}
      <ThreatModel />
      {open && (
        <PrivacyDialogs
          open={open}
          names={page.aliases.map((a) => a.name)}
          hasPin={pin.has_pin}
          onShow={setOpen}
          onDone={(said) => {
            close();
            setNote(said);
            reload();
          }}
          onClose={() => {
            giveUp();
            close();
          }}
        />
      )}
    </>
  );
}
