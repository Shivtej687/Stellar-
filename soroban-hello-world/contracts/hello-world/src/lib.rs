

#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, Address, symbol_short};


// Artwork structure to store artwork details and tokenization info
#[contracttype]
#[derive(Clone)]
pub struct Artwork {
    pub artwork_id: u64,
    pub artist: Address,
    pub title: String,
    pub description: String,
    pub total_tokens: u64,
    pub price_per_token: i128,
    pub created_at: u64,
    pub is_active: bool,
}


// Stake structure to track token ownership
#[contracttype]
#[derive(Clone)]
pub struct Stake {
    pub artwork_id: u64,
    pub owner: Address,
    pub tokens_owned: u64,
}


// Mapping artwork_id to Artwork
#[contracttype]
pub enum ArtworkBook {
    Artwork(u64)
}


// Mapping (artwork_id, owner_address) to Stake
#[contracttype]
pub enum StakeBook {
    Stake(u64, Address)
}


// Counter for artwork IDs
const ARTWORK_COUNT: Symbol = symbol_short!("ART_CNT");


#[contract]
pub struct ArtMarketplace;

#[contractimpl]
impl ArtMarketplace {

    // Function 1: Create a new tokenized artwork
    pub fn create_artwork(
        env: Env, 
        artist: Address, 
        title: String, 
        description: String, 
        total_tokens: u64,
        price_per_token: i128
    ) -> u64 {
        // Verify artist identity
        artist.require_auth();

        // Get and increment artwork counter
        let mut artwork_count: u64 = env.storage().instance().get(&ARTWORK_COUNT).unwrap_or(0);
        artwork_count += 1;

        let timestamp = env.ledger().timestamp();

        // Create new artwork
        let new_artwork = Artwork {
            artwork_id: artwork_count,
            artist: artist.clone(),
            title,
            description,
            total_tokens,
            price_per_token,
            created_at: timestamp,
            is_active: true,
        };

        // Store artwork
        env.storage().instance().set(&ArtworkBook::Artwork(artwork_count), &new_artwork);
        env.storage().instance().set(&ARTWORK_COUNT, &artwork_count);

        // Initialize artist's stake (they own all tokens initially)
        let artist_stake = Stake {
            artwork_id: artwork_count,
            owner: artist.clone(),
            tokens_owned: total_tokens,
        };

        env.storage().instance().set(&StakeBook::Stake(artwork_count, artist), &artist_stake);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Artwork created with ID: {}", artwork_count);
        artwork_count
    }


    // Function 2: Purchase tokens (stakes) in an artwork
    pub fn purchase_tokens(
        env: Env,
        buyer: Address,
        artwork_id: u64,
        token_amount: u64
    ) {
        // Verify buyer identity
        buyer.require_auth();

        // Get artwork details
        let mut artwork = Self::view_artwork(env.clone(), artwork_id);
        
        if !artwork.is_active {
            panic!("Artwork is not active for trading");
        }

        // Get artist's current stake
        let mut artist_stake = Self::view_stake(env.clone(), artwork_id, artwork.artist.clone());

        if artist_stake.tokens_owned < token_amount {
            panic!("Insufficient tokens available");
        }

        // Transfer tokens from artist to buyer
        artist_stake.tokens_owned -= token_amount;

        // Get or create buyer's stake
        let mut buyer_stake = Self::view_stake(env.clone(), artwork_id, buyer.clone());
        buyer_stake.artwork_id = artwork_id;
        buyer_stake.owner = buyer.clone();
        buyer_stake.tokens_owned += token_amount;

        // Update storage
        env.storage().instance().set(&StakeBook::Stake(artwork_id, artwork.artist.clone()), &artist_stake);
        env.storage().instance().set(&StakeBook::Stake(artwork_id, buyer), &buyer_stake);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Purchased {} tokens of artwork {}", token_amount, artwork_id);
    }


    // Function 3: View artwork details by ID
    pub fn view_artwork(env: Env, artwork_id: u64) -> Artwork {
        let key = ArtworkBook::Artwork(artwork_id);
        
        env.storage().instance().get(&key).unwrap_or(Artwork {
            artwork_id: 0,
            artist: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            title: String::from_str(&env, "Not_Found"),
            description: String::from_str(&env, "Not_Found"),
            total_tokens: 0,
            price_per_token: 0,
            created_at: 0,
            is_active: false,
        })
    }


    // Function 4: View stake (token ownership) for a specific artwork and owner
    pub fn view_stake(env: Env, artwork_id: u64, owner: Address) -> Stake {
        let key = StakeBook::Stake(artwork_id, owner.clone());
        
        env.storage().instance().get(&key).unwrap_or(Stake {
            artwork_id: 0,
            owner,
            tokens_owned: 0,
        })
    }
}