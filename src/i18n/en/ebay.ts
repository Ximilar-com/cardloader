// ebay: the table badge, the detail panel section and the "List on eBay" dialog (Ebay.tsx).

export default {
  status: {
    draft: "Unpublished",
    scheduled: "Scheduled",
    listed: "Listed",
    sold: "Sold",
    ended: "Ended",
  },
  badge: {
    draft: "eBay: unpublished",
    scheduled: "eBay: scheduled for {when}",
    listed: "eBay: listed",
    sold: "eBay: sold",
    ended: "eBay: ended",
  },
  section: {
    notOnEbay: "Not on eBay",
    listing: "Listing {id}",
    draftNote: "Not on eBay’s site yet: eBay shows a listing once it is published.",
    scheduledNote: "Goes live on {when}. Buyers don’t see it until then.",
    publish: "Publish",
    reschedule: "Change start",
    endListing: "End listing",
    remove: "Remove from eBay",
  },
  list: {
    title: "List on eBay",
    connectFirst: "Connect your eBay account first.",
    policiesFirst: "Choose your shipping, payment and return policies and where cards ship from first.",
    total: "{cards} · {total}",
    withoutPrice: { one: "{count} without a price", other: "{count} without a price" },
    starting: "Starting…",
    createDrafts: { one: "Prepare {count} listing", other: "Prepare {count} listings" },
    intro:
      "Each card is saved on {site} as an unpublished listing, with its pictures, at a fixed price in {currency}. eBay shows it nowhere until it is published, also not among your drafts there: check the listings here, then publish them from the session. A card’s own price is used when it is in {currency}.",
    introSandbox:
      "Each card is saved in eBay’s sandbox ({site}) as an unpublished listing, with its pictures, at a fixed price in {currency}. eBay shows it nowhere until it is published, also not among your drafts there: check the listings here, then publish them from the session. A card’s own price is used when it is in {currency}.",
    condition: "Condition of ungraded cards",
    gradedNote: "Cards in a graded slab are listed with their grader and grade.",
    loadingCards: "Loading cards…",
    noCards: "No identified cards in this session yet.",
  },
  note: {
    sold: "Sold on eBay",
    live: "Live on eBay — a new price applies to the listing · {note}",
    draft: "Unpublished on eBay already — listing it again updates it · {note}",
    scheduled: "Scheduled on eBay already — listing it again updates it · {note}",
    elsewhere: "On {site}: remove it there to list it here",
  },
};
