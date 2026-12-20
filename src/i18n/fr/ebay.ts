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
      "Chaque carte est enregistrée sur {site} comme une annonce non publiée, avec ses images, à prix fixe en {currency}. eBay ne l’affiche nulle part tant qu’elle n’est pas publiée, pas même parmi vos brouillons : vérifiez les annonces ici, puis publiez-les depuis la session ou depuis la page Places de marché. Le prix de la carte est repris quand il est en {currency}.",
    introSandbox:
      "Chaque carte est enregistrée dans la sandbox d’eBay ({site}) comme une annonce non publiée, avec ses images, à prix fixe en {currency}. eBay ne l’affiche nulle part tant qu’elle n’est pas publiée, pas même parmi vos brouillons : vérifiez les annonces ici, puis publiez-les depuis la session ou depuis la page Places de marché. Le prix de la carte est repris quand il est en {currency}.",
    condition: "État des cartes non gradées",
    gradedNote: "Les cartes dans un slab gradé sont mises en vente avec leur gradeur et leur note.",
    loadingCards: "Chargement des cartes…",
    noCards: "Aucune carte identifiée dans cette session pour l’instant.",
    conditionOwn: "Celui de chaque carte",
    conditionOwnHint: "celui choisi dans les options de son annonce, sinon Near Mint or better",
  },
  note: {
    sold: "Vendue sur eBay",
    live: "En ligne sur eBay — un nouveau prix s’applique à l’annonce · {note}",
    draft: "Déjà sur eBay, non publiée — la remettre en vente met l’annonce à jour · {note}",
    scheduled: "Déjà programmée sur eBay — la remettre en vente met l’annonce à jour · {note}",
    elsewhere: "Sur {site} : retirez-la de là-bas pour la mettre en vente ici",
  },
  state: {
    error: "Erreur",
    changed: "Modifiée",
    changedHint:
      "Modifiée ici depuis qu’eBay a reçu cette annonce. « Mettre à jour sur eBay » envoie les modifications ; la publication d’une annonce non publiée les envoie d’abord.",
  },
  options: {
    open: "Options de l’annonce",
    title: {
      one: "Options de {count} annonce",
      other: "Options de {count} annonces",
    },
    titleOne: "Options de l’annonce de #{seq}",
    hint: "Conservé dans Cardloader. Une annonce déjà sur eBay est marquée « modifiée » jusqu’à sa mise à jour là-bas ; une annonce non publiée est d’abord mise à jour quand vous la publiez.",
    keep: "Laisser tel quel",
    done: {
      one: "{count} annonce modifiée",
      other: "{count} annonces modifiées",
    },
    none: "Rien n’a changé",
    price: {
      label: "Prix ({currency})",
      set: "Un prix",
      percent: "À partir du prix de la carte",
      percentOf: "<field></field> % du prix de la carte",
      change: "Augmenter ou baisser",
      changeBy: "de <field></field> % (−10 le baisse)",
      skipped: {
        one: "{count} carte n’a pas de prix en {currency} comme point de départ et reste telle quelle",
        other: "{count} cartes n’ont pas de prix en {currency} comme point de départ et restent telles quelles",
      },
    },
    condition: {
      label: "État (non gradée)",
      note: "Description",
      notePlaceholder: "Quelques mots sur l’état, p. ex. léger blanchiment au dos",
    },
    offers: {
      label: "Offre directe",
      off: "Non",
      on: "Oui",
      none: "Pas d’offres",
      allowed: "Les acheteurs peuvent faire une offre",
      accept: "Accepter aussitôt à partir de <field></field> % du prix",
      acceptLabel: "Pourcentage du prix accepté aussitôt",
      decline: "Refuser aussitôt en dessous de <field></field> % du prix",
      declineLabel: "Pourcentage du prix en dessous duquel l’offre est refusée",
      hint: "De 1 à 99, le second inférieur au premier. Un champ vide vous laisse répondre à ces offres.",
      accepts: "Les offres de {amount} ({percent} %) ou plus sont acceptées aussitôt.",
      declines: "Les offres inférieures à {amount} ({percent} %) sont refusées aussitôt.",
      asks: "Vous répondez vous-même aux autres offres.",
    },
    shipping: {
      label: "Conditions de livraison",
      usual: "Comme dans les Réglages",
      failed: "Vos conditions de livraison n’ont pas pu être lues sur eBay : {error}",
    },
    specifics: {
      label: "Caractéristiques de l’objet",
      language: "Langue",
      country: "Pays d’origine",
      autographed: "Signée",
      vintage: "Vintage",
      notSaid: "Non précisé",
      byFeatures: "Selon les caractéristiques de la carte",
      hint: "Pour les cartes à collectionner et les cartes de sport ; eBay les reçoit dans la langue de son site. Le fabricant est la Marque de la carte, et une carte dont les Caractéristiques indiquent « Auto » est annoncée comme signée : Modifier… change les deux.",
    },
    description: {
      label: "Description de l’annonce",
      own: "Donner à ces annonces leur propre description",
      kept: "Chaque annonce garde sa description.",
      placeholder: "Laissez vide pour la description que reçoit chaque annonce (Réglages › Vente)",
    },
    sku: {
      label: "Étiquette personnalisée (SKU)",
      automatic: "Automatique",
      hint: "eBay conserve cette étiquette avec l’annonce et ne la montre qu’à vous. Une annonce en a besoin : Cardloader la compose à partir de la session et de la carte quand ce champ est vide. Jusqu’à 50 lettres, chiffres, - _ et . (sans commencer par cl-), et jamais la même pour deux cartes.",
      locked:
        "Une annonce garde son étiquette tant qu’elle est sur eBay. Retirez l’annonce d’eBay pour lui en donner une autre.",
      last: "Préparée la dernière fois sous {sku}",
    },
  },
  description: {
    insert: "Insérer :",
    details:
      "La description de Cardloader : le titre, ce que l’on sait de la carte, et le fait que les images montrent la carte vendue",
    hint: "Texte brut ; une ligne vide commence un nouveau paragraphe. Un élément entre accolades est rempli pour chaque carte, et une ligne dont la carte n’a aucun élément est omise. {details} représente la description de Cardloader.",
    preview: "Aperçu",
    noPreview: "Pas d’aperçu : {error}",
    tooLong:
      "eBay accepte {limit} caractères, et cette description en compte {length} avec sa mise en forme. Raccourcissez-la, sinon l’annonce sera refusée.",
  },
};
export default messages;
