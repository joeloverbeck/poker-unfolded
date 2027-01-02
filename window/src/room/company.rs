//! Follow the places the window shows. The hall lights a frame for a new
//! arrival. At the table “Taking a seat” comes before the occupied place.

use poker_unfolded::Seat;
use running_evening::Arrival;

use crate::play::Table;
use crate::tonight::{Door, MEMBERS};

#[derive(Default)]
pub(super) struct Company {
    last: Option<[Place; 3]>,
}

struct Place {
    member: usize,
    here: bool,
    seated: bool,
}

#[derive(Default)]
pub(super) struct Movement {
    pub hall_arrival: Option<Seat>,
    pub door: bool,
    pub chairs: [bool; 3],
}

impl Company {
    pub fn shown(&mut self, table: &Table) -> Option<Movement> {
        if table.looking_back().is_some() {
            return None;
        }
        let hall = table.hall();
        if hall.is_some_and(|it| it.door() != &Door::Open) {
            return None;
        }
        let mut movement = Movement::default();
        let places = std::array::from_fn(|i| {
            let seat = MEMBERS[i];
            let before = self.last.as_ref().map(|last| &last[i]);
            let (member, arrival) = if let Some(hall) = hall {
                (hall.tonight(seat), hall.arrival(seat))
            } else {
                let member = before.map_or(0, |place| place.member);
                (member, table.arrival(seat).unwrap_or(Arrival::Seated))
            };
            // A replacement already here, or a place occupied at startup, is
            // the first picture of that member. A reconnect isn't a new visit.
            let before = before.filter(|place| place.member == member);
            let here = matches!(
                arrival,
                Arrival::Here | Arrival::TakingTheirSeat(_) | Arrival::Seated
            ) || before.is_some_and(|place| place.here);
            let seated = hall.is_none() && arrival == Arrival::Seated && !table.has_left(seat);
            if let Some(before) = before {
                if here && !before.here {
                    if hall.is_some() {
                        movement.hall_arrival = Some(seat);
                    } else {
                        movement.door = true;
                    }
                }
                // “Going home” is still a full seat. Only the empty place
                // (or a departure in the final totals) sends them out.
                movement.door |= before.seated && !seated;
                movement.chairs[i] = seated != before.seated;
            }
            Place {
                member,
                here,
                seated,
            }
        });
        self.last = Some(places);
        (movement.hall_arrival.is_some() || movement.door || movement.chairs.contains(&true))
            .then_some(movement)
    }
}
