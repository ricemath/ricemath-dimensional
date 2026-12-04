function varargout = reynolds_kinematic(varargin)
% REYNOLDS_KINEMATIC Call the C reynolds_kinematic function.
% Usage: out = ricemath.dimensional.reynolds_kinematic(v, l, nu)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: numeric, text or struct; caller buffers are columns in C row order.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_dimensional_call('reynolds_kinematic', varargin{:});
end
