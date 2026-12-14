// Collections & Boxes: what cards are for ("For sale", "Personal", a consignor's name) and where they are kept
// ("Box 3, Row B"). Both are made, named, coloured and deleted here; cards get them from the
// Cards page, a session's ticked cards, or their session as it scans them.

import clsx from "clsx";
import { ArrowRight, Folders, Package, Pencil, Plus, Trash2 } from "lucide-react";
import { useState, type ReactNode } from "react";
import { useNavigate, useSearchParams } from "react-router-dom";
import { CollectionBadge, CollectionEditor, useInventory } from "../components/Inventory";
import Menu from "../components/Menu";
import Modal from "../components/Modal";
import { toast, toastError } from "../components/Toast";
import { useT } from "../i18n";
import { api, type CardGroup } from "../lib/api";
import { amounts } from "../lib/format";

type Tab = "collections" | "boxes";

export default function CollectionsPage() {
  const t = useT();
  const navigate = useNavigate();
  const [params, setParams] = useSearchParams();
  const tab: Tab = params.get("tab") === "boxes" ? "boxes" : "collections";
  const [inventory, refresh] = useInventory();
  /** A new collection or box, one being changed, one about to be deleted. */
  const [creating, setCreating] = useState<Tab | null>(null);
  const [editing, setEditing] = useState<CardGroup | null>(null);
  const [deleting, setDeleting] = useState<CardGroup | null>(null);
  const boxes = tab === "boxes";
  const groups = boxes ? inventory?.locations : inventory?.collections;
  const show = (g: CardGroup) => navigate("/cards", { state: boxes ? { locationId: g.id } : { collectionId: g.id } });

  return (
    <div className="flex h-full flex-col">
      <header className="flex items-center gap-4 border-b border-slate-200 px-6 py-4 dark:border-slate-800">
        <h1 className="text-lg font-semibold">{t("inventory.places.nav")}</h1>
        <div className="flex rounded-md bg-slate-100 p-0.5 dark:bg-slate-900">
          {(
            [
              ["collections", t("inventory.collection.manageTitle"), Folders],
              ["boxes", t("inventory.places.boxes"), Package],
            ] as const
          ).map(([key, label, Icon]) => (
            <button
              key={key}
              onClick={() => setParams(key === "collections" ? {} : { tab: key })}
              className={clsx(
                "flex items-center gap-1.5 rounded px-3 py-1 text-sm font-medium",
                tab === key
                  ? "bg-white shadow-xs dark:bg-slate-800"
                  : "text-slate-600 hover:text-slate-800 dark:text-slate-400 dark:hover:text-slate-200",
              )}
            >
              <Icon className="h-4 w-4" />
              {label}
            </button>
          ))}
        </div>
        <div className="flex-1" />
        <button className="btn btn-primary" onClick={() => setCreating(tab)}>
          <Plus className="h-4 w-4" /> {boxes ? t("inventory.box.create") : t("inventory.collection.create")}
        </button>
      </header>
      <p className="border-b border-slate-200 px-6 py-2 text-xs text-faint dark:border-slate-800">
        {boxes ? t("inventory.box.hint") : t("inventory.collection.hint")}
      </p>

      <div className="min-h-0 flex-1 overflow-y-auto">
        {groups && groups.length > 0 && (
          <table className="w-full text-sm">
            <thead className="sticky top-0 z-10 bg-white text-left text-xs text-faint uppercase dark:bg-slate-950">
              <tr className="border-b border-slate-200 dark:border-slate-800">
                <th className="px-6 py-2 font-medium">{t("inventory.places.name")}</th>
                <th className="px-3 py-2 text-right font-medium">{t("inventory.places.inStock")}</th>
                <th className="px-3 py-2 text-right font-medium">{t("inventory.places.value")}</th>
                <th className="w-12 pr-4" />
              </tr>
            </thead>
            <tbody>
              {groups.map((g) => (
                <tr
                  key={g.id}
                  onClick={() => show(g)}
                  className="cursor-pointer border-b border-slate-100 hover:bg-slate-50 dark:border-slate-900 dark:hover:bg-slate-900"
                >
                  <td className="px-6 py-2.5">
                    <span className="flex">
                      <CollectionBadge name={g.name} color={g.color} />
                    </span>
                  </td>
                  <td className="px-3 py-2.5 text-right tabular-nums">{g.cards}</td>
                  <td className="px-3 py-2.5 text-right tabular-nums">{amounts(g.values)}</td>
                  <td className="pr-4 text-right" onClick={(e) => e.stopPropagation()}>
                    <Menu
                      label={t("inventory.places.actions", { name: g.name })}
                      items={[
                        { label: t("inventory.collection.showCards"), icon: ArrowRight, onClick: () => show(g) },
                        { label: t("common.edit"), icon: Pencil, onClick: () => setEditing(g) },
                        { label: t("common.delete"), icon: Trash2, danger: true, onClick: () => setDeleting(g) },
                      ]}
                    />
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
        {groups && groups.length === 0 && (
          <p className="p-10 text-center text-sm text-faint">
            {boxes ? t("inventory.box.empty") : t("inventory.collection.empty")}
          </p>
        )}
      </div>

      {creating && <CollectionEditor box={creating === "boxes"} onClose={() => setCreating(null)} onSaved={refresh} />}
      {editing && (
        <CollectionEditor collection={editing} box={boxes} onClose={() => setEditing(null)} onSaved={refresh} />
      )}
      {deleting && (
        <Confirm
          title={t(boxes ? "inventory.box.deleteTitle" : "inventory.collection.deleteTitle", { name: deleting.name })}
          onClose={() => setDeleting(null)}
          onConfirm={() =>
            api.deleteGroup(boxes ? "location" : "collection", deleting.id).then(() => {
              refresh();
              toast(t(boxes ? "inventory.box.deleted" : "inventory.collection.deleted", { name: deleting.name }));
            })
          }
        >
          {boxes ? t("inventory.box.deleteText") : t("inventory.collection.deleteText")}
        </Confirm>
      )}
    </div>
  );
}

function Confirm({
  title,
  onClose,
  onConfirm,
  children,
}: {
  title: string;
  onClose: () => void;
  onConfirm: () => Promise<unknown>;
  children: ReactNode;
}) {
  const t = useT();
  return (
    <Modal
      title={title}
      width="max-w-md"
      onClose={onClose}
      footer={
        <>
          <button className="btn" onClick={onClose}>
            {t("common.cancel")}
          </button>
          <button className="btn btn-danger" onClick={() => void onConfirm().then(onClose).catch(toastError)}>
            {t("common.delete")}
          </button>
        </>
      }
    >
      <p className="text-sm">{children}</p>
    </Modal>
  );
}
