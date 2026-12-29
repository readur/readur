import api from './client'
import type { AddGroupMember, CreateGroup, Group, GroupMember, UpdateGroup } from '../../types/generated'

export type { AddGroupMember, CreateGroup, Group, GroupMember, UpdateGroup } from '../../types/generated'

/** `/groups`, which only administrators may call. */
export const groupService = {
  list: () => {
    return api.get<Group[]>('/groups')
  },

  create: (data: CreateGroup) => {
    return api.post<Group>('/groups', data)
  },

  update: (id: string, data: UpdateGroup) => {
    return api.put<Group>(`/groups/${id}`, data)
  },

  remove: (id: string) => {
    return api.delete(`/groups/${id}`)
  },

  listMembers: (id: string) => {
    return api.get<GroupMember[]>(`/groups/${id}/members`)
  },

  /** Adding an account that is already a member changes nothing. */
  addMember: (id: string, data: AddGroupMember) => {
    return api.post(`/groups/${id}/members`, data)
  },

  removeMember: (id: string, userId: string) => {
    return api.delete(`/groups/${id}/members/${userId}`)
  },
}
