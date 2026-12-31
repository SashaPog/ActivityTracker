import { EmptyScreen } from "../../shell/Empty";
import { icons } from "../../shell/icons";
import { BoneBox } from "../../shell/Loading";

/** While the range's time is asked for: plates where the cards will stand. */
export function PartLoading() {
  return (
    <div className="cats-cards" aria-busy="true">
      {Array.from({ length: 6 }, (_, i) => (
        <BoneBox key={i} height={138} />
      ))}
    </div>
  );
}

/** Instead of every category with 0 s. */
export function NoTime() {
  return (
    <EmptyScreen
      icon={icons.categories}
      title="No time to sort in this period"
      hint="Once something is recorded, its categories show here. You can set up categories and rules now, under Edit categories and rules."
    />
  );
}
