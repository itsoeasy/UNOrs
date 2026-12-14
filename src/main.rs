use rand::{rng, seq::SliceRandom};
use std::{ vec};
use text_io::read;

#[derive(Clone, PartialEq, Debug)]
struct Card<'a> {
    c: &'a str,
    s: &'a str,
}

fn main() {
    let colors = vec!["Red", "Blue", "Yellow", "Green"];
    let symbols = vec!["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "&", "%"];
    let mut deck: Vec<Card> = Vec::new();

    for color in colors.clone() {
        for symbol in symbols.clone() {
            deck.push(Card {
                c: color,
                s: symbol,
            });
            deck.push(Card {
                c: color,
                s: symbol,
            });
        }
    }
    let mut counter = 0;
    loop {
        deck.push(Card { c: "", s: "PLUS4" });
        deck.push(Card { c: "", s: "JOKER" });
        if counter == 4 {
            break;
        } else {
            counter = counter + 1;
        }
    }
    deck.shuffle(&mut rng());

    let mut player1deck: Vec<&Card> = Vec::new();
    let mut player2deck: Vec<&Card> = Vec::new();
    let mut i = 0;
    for card in deck.iter().clone() {
        if i % 2 == 0 {
            player1deck.push(card);
        } else {
            player2deck.push(card);
        }

        i = i + 1;
        if i == 14 {
            break;
        }
    }
    let mut new_deck: Vec<&Card> = vec![];
    for card in deck.iter() {
        if player1deck.contains(&card) == false || !player2deck.contains(&card) == false {
            new_deck.push(&card)
        }
    }
    println!("\n\n");
    println!("
X                  X    XX                X  XXXXXXXXXXXXXXX          
X                  X    XXX               X  X             X          
X                  X    X XXX             X  X             X          
X                  X    X   XX            X  X             X          
X                  X    X    XXX          X  X             X          
X                  X    X      XX         X  X             X          
X                  X    X       XXX       X  X             X          
X                  X    X         XX      X  X             X          
X                  X    X           XX    X  X             X          
X                  X    X            XX   X  X             X          
X                  X    X              XX X  X             X          
XXXXXXXXXXXXXXXXXXXX    X               XXX  XXXXXXXXXXXXXXX          
                                                                      
                                                                      
 XXXXXXXXX  X      X  XXXXXXXXX         XXXXXXXX  XXXXXXXXXX XXXXXXX  
 X       X  X      X      X             X      X  X        X X     XXX
 X       X  X      X      X             X      X  X        X X       X
 X       X  X      X      X             X      X  X        X X       X
 X XXXXXXX  X      X      X             X XXXXXX  XXXXXXXXXX X       X
 X       X  X      X      X             X      X  X        X X       X
 X       X  X      X      X             X      X  X        X X     XXX
 XXXXXXXXX  XXXXXXXX      X             XXXXXXXX  X        X XXXXXXX  ");

 println!("\n\n");

    let mut deck = new_deck.clone();

    print!("Player1 Cards: ");
    for card in player1deck.clone() {
        print!("| {}{} |", card.c, card.s);
    }

    print!("\n");
    print!("Player2 Cards: ");
    for card in player2deck.clone() {
        print!("| {}{} |", card.c, card.s);
    }

    let mut current_card = deck[0];
    let mut playerturn = true;
    println!("\nCURRENT CARD: {}{}", current_card.c, current_card.s);

    loop {
        if playerturn {
            println!("");
            print!("select your Card player1: ");
            let choice: String = read!();
            let choice: usize = choice.parse().unwrap();

            if choice == 10 {
                let value = deck[0];
                deck.remove(0);
                player1deck.push(value);
                println!("\nCURRENT Card: {}{}", current_card.c, current_card.s);
                print_cards(player1deck.clone(), player2deck.clone());
                playerturn = false;
            } else if player1deck[choice].s == "JOKER" {
                player1deck.remove(choice);
                println!("1) RED 2) BLUE 3) YELLOW 4) GREEN");
                let choice: String = read!();
                let choice: usize = choice.parse().unwrap();

                if choice <= 4 && choice >= 1 {
                    if choice == 1 {
                        current_card = &Card { c: "Red", s: "" };
                    } else if choice == 2 {
                        current_card = &Card { c: "Blue", s: "" };
                    } else if choice == 3 {
                        current_card = &Card { c: "Yellow", s: "" };
                    } else if choice == 4 {
                        current_card = &Card { c: "Green", s: "" };
                    }
                    println!("\nCURRENT Card: {}{}", current_card.c, current_card.s);
                    print_cards(player1deck.clone(), player2deck.clone());
                    playerturn = false;
                }
            } else if player1deck[choice].s == "PLUS4" {
                let mut counter = 0;
                loop {
                    player2deck.push(deck[counter]);

                    if counter == 3 {
                        player1deck.remove(choice);
                        println!("1) RED 2) BLUE 3) YELLOW 4) GREEN");
                        let choice: String = read!();
                        let choice: usize = choice.parse().unwrap();

                        if choice <= 4 && choice >= 1 {
                            if choice == 1 {
                                current_card = &Card { c: "Red", s: "" };
                            } else if choice == 2 {
                                current_card = &Card { c: "Blue", s: "" };
                            } else if choice == 3 {
                                current_card = &Card { c: "Yellow", s: "" };
                            } else if choice == 4 {
                                current_card = &Card { c: "Green", s: "" };
                            }
                        }
                        println!("\nCURRENT Card: {}{}", current_card.c, current_card.s);
                        print_cards(player1deck.clone(), player2deck.clone());
                        playerturn = false;
                        break;
                    } else {
                        counter = counter + 1;
                    }
                }
            }else if player1deck[choice].s == "%" || player1deck[choice].s == "&" {
                current_card = player1deck[choice];
                println!("\nCURRENT Card: {}{}", current_card.c, current_card.s);
                player1deck.remove(choice);
                print_cards(player1deck.clone(), player2deck.clone());
                playerturn = true;
            }
            
            else if player1deck[choice].c == current_card.c
                || player1deck[choice].s == current_card.s
            {
                println!("hoorahhh");
                current_card = player1deck[choice];
                println!("\nCURRENT Card: {}{}", current_card.c, current_card.s);
                player1deck.remove(choice);
                print_cards(player1deck.clone(), player2deck.clone());
                playerturn = false;
            }
        }

        if !playerturn {
            println!("");
            print!("select your Card player2: ");
            let choice: String = read!();
            let choice: usize = choice.parse().unwrap();

            if choice == 10 {
                let value = deck[0];
                deck.remove(0);
                player2deck.push(value);
                println!("\nCURRENT Card: {}{}", current_card.c, current_card.s);
                print_cards(player1deck.clone(), player2deck.clone());
                playerturn = true;
            } else if player2deck[choice].s == "JOKER" {
                println!("1) RED 2) BLUE 3) YELLOW 4) GREEN");
                player2deck.remove(choice);
                let choice: String = read!();
                let choice: usize = choice.parse().unwrap();

                if choice <= 4 && choice >= 1 {
                    if choice == 1 {
                        current_card = &Card { c: "Red", s: "" };
                    } else if choice == 2 {
                        current_card = &Card { c: "Blue", s: "" };
                    } else if choice == 3 {
                        current_card = &Card { c: "Yellow", s: "" };
                    } else if choice == 4 {
                        current_card = &Card { c: "Green", s: "" };
                    }
                    println!("\nCURRENT Card: {}{}", current_card.c, current_card.s);

                    print_cards(player1deck.clone(), player2deck.clone());
                    playerturn = true;
                }
            } else if player2deck[choice].s == "PLUS4" {
                let mut counter = 0;
                loop {
                    player1deck.push(deck[counter]);

                    if counter == 3 {
                        println!("1) RED 2) BLUE 3) YELLOW 4) GREEN");
                        player2deck.remove(choice);
                        let choice: String = read!();
                        let choice: usize = choice.parse().unwrap();

                        if choice <= 4 && choice >= 1 {
                            if choice == 1 {
                                current_card = &Card { c: "Red", s: "" };
                            } else if choice == 2 {
                                current_card = &Card { c: "Blue", s: "" };
                            } else if choice == 3 {
                                current_card = &Card { c: "Yellow", s: "" };
                            } else if choice == 4 {
                                current_card = &Card { c: "Green", s: "" };
                            }
                        }
                        println!("\nCURRENT Card: {}{}", current_card.c, current_card.s);
                        print_cards(player1deck.clone(), player2deck.clone());
                        playerturn = true;
                        break;
                    } else {
                        counter = counter + 1;
                    }
                }
            } else if choice <= player1deck.len() && player2deck[choice].c == current_card.c
                || player2deck[choice].s == current_card.s
            {
                println!("hoorahhh");
                current_card = player2deck[choice];
                println!("\nCURRENT Card: {}{}", current_card.c, current_card.s);
                player2deck.remove(choice);
                print_cards(player1deck.clone(), player2deck.clone());
                playerturn = true;
            }
        };

        if player1deck.is_empty() || player2deck.is_empty() {
            print_end();
            break;
        }
    }
}

fn print_cards(cards: Vec<&Card>, cards2: Vec<&Card>) {
    print!("Player1 Cards: ");
    for card in cards.clone() {
        print!("| {}{} |", card.c, card.s);
    }

    print!("\n");
    print!("Player2 Cards: ");
    for card in cards2.clone() {
        print!("| {}{} |", card.c, card.s);
    }
}

fn print_end() {
    print!("
            X         X       X           X     XXXXXXXXX    X        X
            X         X       X           X    X         X   XXX      X
            X         X       X           X    X         X   X XX     X
            X         X       X           X    X         X   X  XX    X
            X         X       X           X    X         X   X   XX   X
            X         X       X     XXX   X    X         X   X    XX  X
            X         X       X    XX X   X    X         X   X     XX X
            X         X       X  XXX   X  X    X         X   X      XXX
            X         X       X XX      XXX    X         X   X       XX
            XXXXXXXXXXX       XXX        XX     XXXXXXXXX    X        X
            ")
}