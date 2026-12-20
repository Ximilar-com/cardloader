import type { Messages } from "..";
import type en from "../en/chat";

const messages: Messages<typeof en> = {
  start: {
    heading: "Posez une question sur vos cartes, ou faites faire quelque chose",
    text: "L’assistant lit vos sessions, cartes, prix, annonces et boîtes. Il peut aussi lancer des sessions, vérifier des cartes et préparer des annonces pour vous.",
    examples: {
      analyse: "Analyse le dossier …",
      valuable: "Quelle carte de ma dernière session vaut le plus ?",
      listings: "Combien de mes annonces sont en ligne sur eBay ?",
      boxes: "Combien de cartes y a-t-il dans chaque boîte ?",
    },
  },
  input: {
    first: "Posez une question sur vos cartes…",
    next: "Écrivez un message…",
    send: "Envoyer",
    stop: "Arrêter",
    keys: "Entrée envoie · Maj + Entrée commence une nouvelle ligne",
  },
  model: {
    service: "Service",
    model: "Modèle",
    noKey: "Il n’y a pas encore de clé API {service}. <link>Ajoutez-en une dans les Réglages</link>",
    sends:
      "{service} reçoit vos messages et ce que l’assistant consulte pour y répondre : noms de cartes et de sessions, prix, notes, chemins de dossiers, annonces et, quand il regarde une carte, ses images. La facturation se fait au token, sur votre clé.",
  },
  mode: {
    label: "Modifications",
    ask: "Demander avant chaque modification",
    askHint: "La lecture se fait tout de suite. Ce qui modifie quelque chose attend votre oui.",
    run: "Lancer et vérifier sans demander",
    runHint:
      "Sessions, vérifications et modifications se font tout de suite. Places de marché, suppressions et réglages demandent toujours.",
  },
  list: {
    empty: "Pas encore de conversations. Elles apparaîtront ici.",
    name: "Conversation",
    model: "Modèle",
    messages: "Messages",
    tokens: "Tokens",
    updated: "Dernier message",
    answering: "Répond…",
    asks: "Vous attend",
    actions: "Actions pour {name}",
    deleteTitle: "Supprimer « {name} » ?",
    deleteText: "La conversation est supprimée de cet ordinateur. Ce que l’assistant a modifié reste tel quel.",
    deleted: "Conversation supprimée",
  },
  back: "Toutes les conversations",
  newChat: "Nouveau chat",
  gone: "Cette conversation n’existe plus.",
  thinking: "Réfléchit…",
  step: {
    running: "En cours…",
    waiting: "Ensuite",
    failed: "Échec",
    declined: "Refusé",
    notRun: "Non exécuté",
    answered: "Réponse",
    pictures: {
      one: "{count} image",
      other: "{count} images",
    },
  },
  ask: {
    title: "L’assistant veut :",
    allow: "Autoriser",
    decline: "Refuser",
    run: "Cela lance ou modifie des sessions et des cartes.",
    market:
      "Cela modifie des annonces sur eBay ou écrit des fichiers pour les places de marché. Publier peut entraîner des frais.",
    delete: "Cela supprime de Cardloader et ne peut pas être annulé.",
    settings: "Cela modifie les valeurs par défaut des nouvelles sessions.",
  },
  note: {
    stopped: "Arrêté.",
    steps: "L’assistant s’est arrêté après de nombreuses étapes. Écrivez « continue » pour qu’il poursuive.",
    empty: "Le modèle n’a pas répondu. Reposez la question.",
    error: "Pas de réponse : {error}",
  },
};
export default messages;
