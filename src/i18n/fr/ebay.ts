import type { Messages } from "..";
import type en from "../en/ebay";

const messages: Messages<typeof en> = {
  status: {
    draft: "Non publiée",
    scheduled: "Programmée",
    listed: "En ligne",
    sold: "Vendue",
    ended: "Terminée",
  },
  badge: {
    draft: "eBay : non publiée",
    scheduled: "eBay : programmée pour le {when}",
    listed: "eBay : en ligne",
    sold: "eBay : vendue",
    ended: "eBay : terminée",
  },
  section: {
    notOnEbay: "Pas sur eBay",
    listing: "Annonce {id}",
    draftNote: "Pas encore sur le site d’eBay : eBay affiche une annonce une fois publiée.",
    scheduledNote: "Mise en ligne le {when}. D’ici là, les acheteurs ne la voient pas.",
    publish: "Publier",
    reschedule: "Modifier le début",
    endListing: "Terminer l’annonce",
    remove: "Retirer d’eBay",
  },
  list: {
    title: "Mettre en vente sur eBay",
    connectFirst: "Connectez d’abord votre compte eBay.",
    policiesFirst:
      "Choisissez d’abord vos politiques d’expédition, de paiement et de retour, ainsi que le lieu d’expédition des cartes.",
    total: "{cards} · {total}",
    withoutPrice: { one: "{count} sans prix", other: "{count} sans prix" },
    starting: "Démarrage…",
    createDrafts: { one: "Préparer {count} annonce", other: "Préparer {count} annonces" },
    intro:
      "Chaque carte est enregistrée sur {site} comme une annonce non publiée, avec ses images, à prix fixe en {currency}. eBay ne l’affiche nulle part tant qu’elle n’est pas publiée, pas même parmi vos brouillons : vérifiez les annonces ici, puis publiez-les depuis la session. Le prix de la carte est repris quand il est en {currency}.",
    introSandbox:
      "Chaque carte est enregistrée dans la sandbox d’eBay ({site}) comme une annonce non publiée, avec ses images, à prix fixe en {currency}. eBay ne l’affiche nulle part tant qu’elle n’est pas publiée, pas même parmi vos brouillons : vérifiez les annonces ici, puis publiez-les depuis la session. Le prix de la carte est repris quand il est en {currency}.",
    condition: "État des cartes non gradées",
    gradedNote: "Les cartes dans un slab gradé sont mises en vente avec leur gradeur et leur note.",
    loadingCards: "Chargement des cartes…",
    noCards: "Aucune carte identifiée dans cette session pour l’instant.",
  },
  note: {
    sold: "Vendue sur eBay",
    live: "En ligne sur eBay — un nouveau prix s’applique à l’annonce · {note}",
    draft: "Déjà sur eBay, non publiée — la remettre en vente met l’annonce à jour · {note}",
    scheduled: "Déjà programmée sur eBay — la remettre en vente met l’annonce à jour · {note}",
    elsewhere: "Sur {site} : retirez-la de là-bas pour la mettre en vente ici",
  },
};
export default messages;
